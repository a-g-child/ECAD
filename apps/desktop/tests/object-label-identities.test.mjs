/** Composite caption identities stay typed; other bridge objects still require canonical IDs. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import vm from 'node:vm';
import ts from 'typescript';
const exports = {};
vm.runInNewContext(
  ts.transpileModule(await readFile(new URL('../src/bridge/types.ts', import.meta.url), 'utf8'), {
    compilerOptions: { module: ts.ModuleKind.CommonJS },
  }).outputText,
  { exports },
);
const { validateReply } = exports;
const id = '00000000000000000000000000000001';
function reply(kind, identity) {
  return {
    snapshot: {
      bridge_version: 1,
      project_handle: 'local',
      revision: { epoch: '1', sequence: '0' },
      drawing_documents: [],
      sheets: [],
      sheet_frames: [],
      drawing_lists: [],
      objects: [],
      scene: [{ target: { kind, id: identity }, points: [[0, 0]] }],
      actions: [],
    },
  };
}
test('live captions accept exact typed owner identities without weakening ordinary target checks', () => {
  for (const key of [`symbol:${id}`, `anchor:${id}`, `cable:${id}:${id}`])
    assert.doesNotThrow(() => validateReply(reply('object_label', key)));
  for (const key of [
    id,
    `symbol:${id}:extra`,
    `anchor:bad`,
    `cable:${id}`,
    `cable:${id}:bad`,
    `device:${id}`,
  ])
    assert.throws(() => validateReply(reply('object_label', key)), /Invalid object identity/);
  assert.doesNotThrow(() => validateReply(reply('symbol', id)));
  assert.throws(() => validateReply(reply('symbol', `symbol:${id}`)), /Invalid object identity/);
});
