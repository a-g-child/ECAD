/** Real Tauri/WKWebView window smoke. Build with `npm run desktop:build -- --debug` first. */
import { spawn } from 'node:child_process';
import { mkdtemp, readFile, writeFile, mkdir } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { resolve } from 'node:path';
const catalogue = process.argv.includes('--cables') ? 'cable' : 'symbol';
const root = resolve(import.meta.dirname, '../../..');
const directory = await mkdtemp(resolve(tmpdir(), 'ecad-native-library-'));
const executable = resolve(
  root,
  'apps/desktop/src-tauri/target/debug',
  process.platform === 'win32' ? 'ecad-desktop.exe' : 'ecad-desktop',
);
await writeFile(
  resolve(directory, `${catalogue}-library-window.json`),
  JSON.stringify({ x: 2000000, y: -2000000, width: 4000, height: 3000 }),
);
let output = '';
const app = spawn(executable, [], {
  env: {
    ...process.env,
    ECAD_NATIVE_SMOKE_DIR: directory,
    ECAD_NATIVE_SMOKE_MODE: catalogue === 'cable' ? 'cables' : 'symbols',
  },
  stdio: ['ignore', 'pipe', 'pipe'],
});
app.stdout.on('data', (b) => {
  output += b;
});
app.stderr.on('data', (b) => {
  output += b;
});
const timer = setTimeout(() => {
  output += '\nNative smoke timed out';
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
  resolve(root, `target/native-${catalogue}-library-smoke.log`),
  `${result}\n${output}\nTemporary preferences: ${directory}\n`,
);
if (code !== 0 || result !== 'passed')
  throw new Error(`${result}\n${output}\nPreferences: ${directory}`);
console.log(`Native ${catalogue}-library smoke passed (${process.platform}/${process.arch}).`);
