/** Real native IPC/webview lifecycle with scripted chooser outcomes, not OS panel automation. */
import { spawn } from 'node:child_process';
import { mkdtemp, readFile, writeFile, mkdir } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { resolve } from 'node:path';
const root = resolve(import.meta.dirname, '../../..');
const directory = await mkdtemp(resolve(tmpdir(), 'ecad-native-dialog-'));
const executable = resolve(
  root,
  process.env.CARGO_TARGET_DIR ?? 'apps/desktop/src-tauri/target',
  'debug',
  process.platform === 'win32' ? 'ecad-desktop.exe' : 'ecad-desktop',
);
const mode = process.argv[2] ?? 'dialogs';
if (!['dialogs', 'close-save', 'close-discard', 'projects'].includes(mode))
  throw new Error('Unknown dialog smoke mode');
if (mode === 'projects') {
  await writeFile(
    resolve(directory, 'projects.json'),
    JSON.stringify({ folders: [directory], recent: [] }),
  );
  const project = await readFile(
    resolve(root, 'crates/ecad-adapters/tests/fixtures/minimal-v13.json'),
  );
  await writeFile(resolve(directory, 'Sample.ecad'), project);
  await writeFile(resolve(directory, 'Broken.ecad'), 'invalid project');
}
const app = spawn(executable, [], {
  env: { ...process.env, ECAD_NATIVE_SMOKE_DIR: directory, ECAD_NATIVE_SMOKE_MODE: mode },
  stdio: ['ignore', 'pipe', 'pipe'],
});
let output = '';
app.stdout.on('data', (b) => {
  output += b;
});
app.stderr.on('data', (b) => {
  output += b;
});
const timer = setTimeout(() => {
  output += '\nNative dialog smoke timed out';
  app.kill('SIGTERM');
}, 120000);
const code = await new Promise((resolve, reject) => {
  app.on('error', reject);
  app.on('exit', resolve);
}).finally(() => clearTimeout(timer));
let result = await readFile(resolve(directory, 'result.txt'), 'utf8').catch(
  () => 'No native smoke result',
);
if (mode.startsWith('close-') && code === 0) {
  const trace = await readFile(resolve(directory, 'trace.txt'), 'utf8');
  const project = JSON.parse(await readFile(resolve(directory, 'project.ecad'), 'utf8'));
  if (
    trace.includes('confirming ' + mode) &&
    (project.metadata['project.title'] === 'Close regression') === (mode === 'close-save')
  )
    result = 'passed';
}
await mkdir(resolve(root, 'target'), { recursive: true });
await writeFile(
  resolve(root, `target/native-${mode === 'dialogs' ? 'dialog' : mode}-smoke.log`),
  `${result}\n${output}\nTemporary preferences: ${directory}\n`,
);
if (code !== 0 || result !== 'passed')
  throw new Error(`${result}\n${output}\nPreferences: ${directory}`);
console.log(`Native ${mode} smoke passed (${process.platform}/${process.arch}).`);
