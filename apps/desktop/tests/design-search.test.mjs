/** Search ranking and guarded navigation retain exact identities through delayed editor work. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import vm from 'node:vm';
import ts from 'typescript';
async function compile(file, imports = {}) {
  const exports = {};
  vm.runInNewContext(
    ts.transpileModule(await readFile(new URL(`../src/${file}.ts`, import.meta.url), 'utf8'), {
      compilerOptions: { module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2022 },
    }).outputText,
    { exports, structuredClone, require: (id) => imports[id] },
  );
  return exports;
}
const model = await compile('workspace/design-search');
const { DesignSearchNavigation } = await compile('workspace/design-search-navigation', {
  './design-search': model,
});
const row = (kind, id, label, context = 'Project', terms = []) => ({
  category: kind === 'conductor' ? 'wire' : kind,
  target: kind === 'sheet' ? { kind: 'sheet', id } : { kind: 'object', target: { kind, id } },
  label,
  context,
  terms,
});
const rows = [
  row('device', 'd1', '-Sensor', 'Conveyor / Left'),
  row('device', 'd2', '-Sensor', 'Conveyor / Right'),
  row('conductor', 'w', 'Wire 0007', '-Controller : 1 → -Sensor : 2 · C1', [
    '0007',
    'wire conductor',
  ]),
  row('cable', 'c', 'C1'),
  row('sheet', 's', 'S1 · Detail Ω', 'Electrical drawings'),
];
const context = () => ({
  revision: { epoch: 'e', sequence: '1' },
  view: 'v',
  sheet: 's',
  selection: [],
  focus: 'canvas',
});
const snapshot = () => ({
  project_handle: 'p',
  revision: context().revision,
  design_search: structuredClone(rows),
  sheets: [{ id: 's' }],
});
test('design search preserves leading zeroes, Unicode, duplicate targets and deterministic multiword ranking', () => {
  const source = structuredClone(rows),
    before = JSON.stringify(source);
  assert.deepEqual(model.searchDesignObjects(source, '  ＷＩＲＥ ０００７ ').map(model.designKey), [
    'conductor:w',
  ]);
  assert.deepEqual(model.searchDesignObjects(source, 'conveyor sensor').map(model.designKey), [
    'device:d1',
    'device:d2',
  ]);
  assert.deepEqual(model.searchDesignObjects(source, 'Ｓ１ Ω').map(model.designKey), ['sheet:s']);
  assert.deepEqual(model.searchDesignObjects(source, '0007').map(model.designKey), ['conductor:w']);
  assert.deepEqual(model.searchDesignObjects(source, 'no such object'), []);
  assert.equal(JSON.stringify(source), before);
});
test('visible identity suffixes disambiguate even colliding duplicate names', () => {
  const source = [
    row('device', '10000000000000000000000000000001', 'Same'),
    row('device', '20000000000000000000000000000001', 'Same'),
  ];
  assert.notEqual(model.identitySuffix(source[0], source), model.identitySuffix(source[1], source));
  assert.equal(model.identitySuffix(source[0], source), source[0].target.target.id);
  const typed = [
    row('device', source[0].target.target.id, 'Device'),
    row('conductor', source[0].target.target.id, 'Wire'),
  ];
  assert.equal(model.identitySuffix(typed[0], typed), '00000001');
});
test('search capture rejects project, revision, editor, view and selection changes while ignoring modal focus', () => {
  const captured = { project: 'p', context: context() },
    current = snapshot();
  assert.equal(model.currentSearch(captured, current, { ...context(), focus: 'text' }), true);
  for (const patch of [
    { revision: { epoch: 'e', sequence: '2' } },
    { view: 'other' },
    { sheet: 'other' },
    { selection: [{ kind: 'device', id: 'd1' }] },
    { editor: { epoch: 'x', sequence: '1' } },
  ])
    assert.equal(model.currentSearch(captured, current, { ...context(), ...patch }), false);
  assert.equal(
    model.currentSearch(captured, { ...current, project_handle: 'other' }, context()),
    false,
  );
  assert.equal(
    model.currentSearch(
      captured,
      { ...current, revision: { epoch: 'e', sequence: '2' } },
      context(),
    ),
    false,
  );
});
function navigation() {
  let current = snapshot(),
    ctx = context(),
    pending = false,
    blocked = false;
  const dispatched = [],
    opened = [],
    messages = [];
  const nav = new DesignSearchNavigation({
    snapshot: () => current,
    context: () => ctx,
    pending: () => pending,
    blocked: () => blocked,
    run: (fn) => fn(),
    dispatch: async (id, context) => dispatched.push({ id, context }),
    openSheet: async (id, captured) => {
      opened.push({ id, captured });
      return true;
    },
    status: (s) => messages.push(s),
  });
  return {
    nav,
    dispatched,
    opened,
    messages,
    capture: () => ({ project: 'p', context: structuredClone(ctx) }),
    set: (patch) => {
      if (patch.snapshot) current = patch.snapshot;
      if (patch.context) ctx = patch.context;
      if ('pending' in patch) pending = patch.pending;
      if ('blocked' in patch) blocked = patch.blocked;
    },
  };
}
test('physical results reveal through the existing dispatcher without replacing captured source context', async () => {
  const f = navigation(),
    captured = f.capture();
  await f.nav.open(rows[1], captured);
  assert.equal(f.dispatched[0].id, 'selection.find_in_explorer');
  assert.deepEqual(structuredClone(f.dispatched[0].context.selection), [
    { kind: 'device', id: 'd2' },
  ]);
  assert.deepEqual(f.dispatched[0].context.revision, captured.context.revision);
  assert.deepEqual(captured.context.selection, []);
  assert.equal(f.opened.length, 0);
});
test('pending, blocked, stale, definition and foreign results cannot navigate or complete input', async () => {
  for (const patch of [
    { pending: true },
    { blocked: true },
    { snapshot: { ...snapshot(), project_handle: 'other' } },
    { context: { ...context(), selection: [{ kind: 'device', id: 'd1' }] } },
    { snapshot: { ...snapshot(), symbol_editor: {} } },
  ]) {
    const f = navigation(),
      captured = f.capture();
    f.set(patch);
    await f.nav.open(rows[0], captured);
    assert.equal(f.dispatched.length + f.opened.length, 0);
    assert.equal(f.messages.length, 1);
  }
  const f = navigation();
  await f.nav.open(row('device', 'foreign', 'Other'), f.capture());
  assert.equal(f.dispatched.length, 0);
});
test('sheet search passes its exact project/revision capture to the canonical editor owner', async () => {
  const f = navigation(),
    captured = f.capture();
  await f.nav.open(rows[4], captured);
  assert.equal(f.opened[0].id, 's');
  assert.deepEqual(f.opened[0].captured, captured);
  assert.equal(f.dispatched.length, 0);
});
test('editor activation retains the old search revision across asynchronous preparation instead of rebasing it', async () => {
  let release;
  const held = new Promise((resolve) => {
    release = resolve;
  });
  const requests = [],
    failures = [];
  const { EditorWorkspace } = await compile('workspace/editor-workspace', {
    './editor-tabs': {
      EditorTabs: class {
        focusActive() {}
      },
    },
    '../shared/controls/ui': {},
    '../bridge/transport': {
      inputId: () => '1',
      send: async (r) => {
        requests.push(r);
        throw new Error('stale revision');
      },
    },
  });
  let current = context();
  const workspace = new EditorWorkspace(
    { editorTabs: {} },
    {},
    { prepareSwitch: async () => true },
    { prepareSwitch: async () => true },
    () => current,
    async () => {},
    async (fn) => {
      try {
        await fn();
      } catch (e) {
        failures.push(e);
      }
    },
    () => true,
    () => held,
  );
  workspace.snapshot = snapshot();
  const captured = { project: 'p', context: context() };
  const opened = workspace.openSheet('s', captured);
  current = { ...context(), revision: { epoch: 'e', sequence: '2' } };
  workspace.snapshot = { ...snapshot(), revision: current.revision };
  release(true);
  assert.equal(await opened, false);
  assert.deepEqual(requests[0].context.revision, captured.context.revision);
  assert.equal(requests[0].target.sheet, 's');
  assert.equal(failures.length, 1);
  assert.equal(workspace.opened.size, 0);
});
