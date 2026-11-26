/** Run a small selection through the same Rust-backed harness as the integration suite. */
import { run } from 'node:test';

const [profile, ...fragments] = process.argv.slice(2);
const smoke = [
  'real property edit, validation geometry stability, guarded save and exact undo/redo',
  'move group previews connected routes, cancels cleanly and commits one exact undoable edit',
  'overlay workbench surfaces leave gutters available to drawing input and retain bounded menus and keyboard rails',
];
const names = profile === 'ui-smoke' ? smoke : fragments;
if (!names.length || names.some((name) => !name.trim())) throw new Error('Supply a workflow name.');
const escape = (text) => text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
const patterns = names.map((name) => new RegExp(escape(name), 'i'));
const matched = new Set();
let count = 0;
for await (const { type, data } of run({
  files: ['tests/editor.test.mjs'],
  testNamePatterns: patterns,
})) {
  if (type === 'test:stderr' || type === 'test:stdout') process.stderr.write(data.message);
  if (type === 'test:fail') {
    console.error(data.name, data.details.error);
    process.exitCode = 1;
  }
  if (type !== 'test:pass' || data.skip || data.todo || data.name.endsWith('editor.test.mjs'))
    continue;
  for (const [i, pattern] of patterns.entries()) {
    if (pattern.test(data.name)) matched.add(names[i]);
  }
  count++;
  console.log('PASS', data.name);
}
for (const name of names) {
  if (!matched.has(name)) {
    console.error('No passing workflow matched:', name);
    process.exitCode = 1;
  }
}
console.log(count, 'workflow(s) passed');
