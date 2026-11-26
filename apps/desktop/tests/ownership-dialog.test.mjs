/** Undoable ownership operations consume only the captured core proposal, without a confirmation. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import vm from 'node:vm';
import ts from 'typescript';
async function fixture(send) {
  const exports = {};
  let input = 0;
  vm.runInNewContext(
    ts.transpileModule(
      await readFile(new URL('../src/workspace/ownership-edit.ts', import.meta.url), 'utf8'),
      { compilerOptions: { module: ts.ModuleKind.CommonJS } },
    ).outputText,
    { exports, require: () => ({ send, inputId: () => String(++input) }) },
  );
  return exports.commitOwnership;
}
test('ownership actions consume the captured token without opening a UI or guessing another root', async () => {
  const requests = [],
    reply = { snapshot: {} };
  const commit = await fixture(async (r) => {
    requests.push(structuredClone(r));
    return reply;
  });
  assert.equal(await commit({ token: 'captured-a', root: 'root-a' }), reply);
  assert.deepEqual(requests, [{ type: 'ownership_commit', token: 'captured-a', input: '1' }]);
});
test('failed ownership actions release only their exact captured proposal and preserve the original error', async () => {
  const requests = [],
    failure = new Error('Document changed');
  const commit = await fixture(async (r) => {
    requests.push(structuredClone(r));
    throw failure;
  });
  await assert.rejects(commit({ token: 'captured-a' }), (error) => error === failure);
  assert.deepEqual(requests, [
    { type: 'ownership_commit', token: 'captured-a', input: '1' },
    { type: 'ownership_cancel', token: 'captured-a', input: '2' },
  ]);
});
