/** Continuation captures scope and retains creation intent without cloning placed identities. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import vm from 'node:vm';
import ts from 'typescript';
const exports = {};
vm.runInNewContext(
  ts.transpileModule(
    await readFile(
      new URL('../src/shared/tools/placement-continuation.ts', import.meta.url),
      'utf8',
    ),
    { compilerOptions: { module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2022 } },
  ).outputText,
  { exports, structuredClone },
);
const { PlacementContinuation, nextDesignation } = exports;
function setup() {
  let snapshot = { project_handle: 'p', revision: { epoch: 'e', sequence: '1' }, objects: [] },
    blocked = false;
  const context = {
      revision: snapshot.revision,
      selection: [{ kind: 'label', id: 'old' }],
      sheet: 's',
      view: 'v',
      focus: 'text',
    },
    messages = [];
  const owner = new PlacementContinuation({
    snapshot: () => snapshot,
    context: () => ({ ...context, revision: snapshot.revision }),
    blocked: () => blocked,
    status: (m) => messages.push(m),
  });
  const capture = owner.capture();
  snapshot = { ...snapshot, revision: { epoch: 'e', sequence: '2' } };
  const reply = { snapshot: structuredClone(snapshot) };
  return {
    owner,
    capture,
    reply,
    snapshot,
    context,
    messages,
    block: () => {
      blocked = true;
    },
    replace: (s) => {
      snapshot = s;
    },
  };
}
test('continuation keeps original project/sheet and adopts only the just-committed revision with empty selection', () => {
  const h = setup(),
    next = h.owner.resume(h.capture, h.reply);
  assert.deepEqual(next.context.revision, h.reply.snapshot.revision);
  assert.deepEqual(Array.from(next.context.selection), []);
  assert.equal(next.context.focus, 'canvas');
  assert.equal(next.context.sheet, 's');
});
test('foreign, stale, equal-content reload, definition, pending and moved-sheet continuations stop without rebasing', () => {
  for (const kind of [
    'project',
    'revision',
    'reload',
    'definition',
    'pending',
    'sheet',
    'view',
    'no-commit',
  ]) {
    const h = setup();
    if (kind === 'project') h.snapshot.project_handle = 'other';
    if (kind === 'revision') h.snapshot.revision.sequence = '3';
    if (kind === 'reload') h.snapshot.revision.epoch = 'new';
    if (kind === 'definition') h.snapshot.symbol_editor = {};
    if (kind === 'pending') h.block();
    if (kind === 'sheet') h.context.sheet = 'elsewhere';
    if (kind === 'view') h.context.view = 'elsewhere';
    if (kind === 'no-commit') h.reply.snapshot.revision = h.capture.context.revision;
    assert.equal(h.owner.resume(h.capture, h.reply), null, kind);
    assert.equal(h.messages.length, 1, kind);
  }
});
test('designation suggestions preserve exact suffixes and skip occupied labels', () => {
  assert.equal(nextDesignation('-X001', ['-X002', '-X003']), '-X004');
  assert.equal(nextDesignation('Pump', ['Pump2']), 'Pump3');
  assert.equal(nextDesignation('X9007199254740993', []), 'X9007199254740994');
});
test('new-device continuation preserves body and terminal numbers; representations retain only explicit equipment identity', () => {
  const h = setup(),
    source = {
      text: '-X01',
      position: ['1', '2'],
      symbol: 'body@revision',
      mapping: [{ pin: 'p', terminal: null, number: '001' }],
      token: 'do not copy',
      id: 'do not copy',
    };
  const next = h.owner.symbol(source, source.text, ['20', '30'], {
    objects: [{ target: { kind: 'device', id: 'new' }, label: '-X02' }],
  });
  assert.equal(next.text, '-X03');
  assert.equal(next.symbol, source.symbol);
  assert.deepEqual(next.mapping, source.mapping);
  assert.equal(next.token, undefined);
  assert.equal(next.id, undefined);
  next.mapping[0].number = 'changed';
  assert.equal(source.mapping[0].number, '001');
  const representation = h.owner.symbol({ ...source, device: 'existing' }, 'stale', ['0', '0'], {
    objects: [{ target: { kind: 'device', id: 'existing' }, label: 'Actual equipment' }],
  });
  assert.equal(representation.device, 'existing');
  assert.equal(representation.text, 'Actual equipment');
});
