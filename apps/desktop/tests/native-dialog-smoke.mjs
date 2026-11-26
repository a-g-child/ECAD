/** Real native IPC/webview lifecycle with scripted chooser outcomes, not OS panel automation. */
import { spawn } from 'node:child_process';
import { mkdtemp, readFile, writeFile, mkdir } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { resolve } from 'node:path';
const root = resolve(import.meta.dirname, '../../..');
const directory = await mkdtemp(resolve(tmpdir(), 'ecad-native-dialog-'));
const executable = resolve(
  root,
  'apps/desktop/src-tauri/target/debug',
  process.platform === 'win32' ? 'ecad-desktop.exe' : 'ecad-desktop',
);
const app = spawn(executable, [], {
  env: { ...process.env, ECAD_NATIVE_SMOKE_DIR: directory, ECAD_NATIVE_SMOKE_MODE: 'dialogs' },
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
const result = await readFile(resolve(directory, 'result.txt'), 'utf8').catch(
  () => 'No native smoke result',
);
await mkdir(resolve(root, 'target'), { recursive: true });
await writeFile(
  resolve(root, 'target/native-dialog-smoke.log'),
  `${result}\n${output}\nTemporary preferences: ${directory}\n`,
);
if (code !== 0 || result !== 'passed')
  throw new Error(`${result}\n${output}\nPreferences: ${directory}`);
console.log(
  `Native dialog smoke passed (${process.platform}/${process.arch}); chooser outcomes were scripted.`,
);
