/** Personal camera storage and exact navigation paths remain separate from document/selection state. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import vm from 'node:vm';
import ts from 'typescript';
async function compile(file, imports = {}, globals = {}) {
  const exports = {};
  vm.runInNewContext(
    ts.transpileModule(
      await readFile(new URL(`../src/workspace/${file}.ts`, import.meta.url), 'utf8'),
      { compilerOptions: { module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2022 } },
    ).outputText,
    { exports, structuredClone, require: (id) => imports[id], ...globals },
  );
  return exports;
}
const storeModule = await compile('camera-views-store'),
  { CameraViewsStore, validCamera } = storeModule;
const { hierarchyTrail } = await compile('hierarchy-trail');
const { EditorCameras } = await compile('editor-cameras', { './camera-views-store': storeModule });
const choice = (id) => ({ id, label: `Sheet ${id}` }),
  edge = (a, b) => ({ source: choice(a), destination: choice(b) });
test('trail uses only contiguous real visits and preserves cycles without inventing containment parents', () => {
  const s = {
    hierarchy_trail: [
      edge('unrelated', 'elsewhere'),
      edge('A', 'B'),
      edge('B', 'C'),
      edge('C', 'A'),
    ],
  };
  assert.deepEqual(
    Array.from(hierarchyTrail(s, 'A'), (r) => [r.id, r.steps]),
    [
      ['A', 3],
      ['B', 2],
      ['C', 1],
      ['A', 0],
    ],
  );
  assert.equal(hierarchyTrail(s, 'other').length, 0);
  s.hierarchy_trail[3].source = null;
  assert.equal(hierarchyTrail(s, 'A').length, 0);
});
function storage() {
  let raw = null,
    fail = false;
  return {
    getItem: () => raw,
    setItem: (key, value) => {
      if (fail) throw Error('quota');
      raw = value;
    },
    seed: (v) => {
      raw = v;
    },
    raw: () => raw,
    fail: () => {
      fail = true;
    },
  };
}
const row = (scope = 'sheet-1', name = 'Overview') => ({
  scope,
  name,
  compatibility: 'layout',
  box: [-10, 20, 100, 80],
});
test('named cameras merge scopes, survive reloading the store and reject malformed writes without corrupting saved data', () => {
  const memory = storage(),
    store = new CameraViewsStore(memory);
  assert.equal(
    store.update((rows) => [...rows, row()]),
    '',
  );
  assert.equal(
    store.update((rows) => [...rows, row('sheet-2')]),
    '',
  );
  assert.equal(new CameraViewsStore(memory).read().entries.length, 2);
  const before = memory.raw();
  assert.ok(store.update((rows) => [...rows, { ...row('other'), box: [0, 0, -1, 1] }]));
  assert.equal(memory.raw(), before);
  memory.fail();
  assert.match(
    store.update((rows) => [...rows, row('third')]),
    /quota/,
  );
  assert.equal(memory.raw(), before);
});
test('unsupported, duplicate, excessive and unavailable preferences remain intact until an explicit reset', () => {
  for (const raw of [
    '{broken',
    JSON.stringify({ version: 9, entries: [] }),
    JSON.stringify({ version: 1, entries: [row(), row()] }),
    JSON.stringify({
      version: 1,
      entries: Array.from({ length: 25 }, (_, n) => row('s', String(n))),
    }),
  ]) {
    const memory = storage();
    memory.seed(raw);
    const store = new CameraViewsStore(memory);
    assert.ok(store.read().issue);
    assert.ok(store.update(() => []));
    assert.equal(memory.raw(), raw);
    assert.equal(store.reset(), '');
    assert.equal(store.read().issue, '');
  }
  assert.ok(
    new CameraViewsStore({
      getItem() {
        throw Error('disabled');
      },
      setItem() {},
    }).read().issue,
  );
  for (const box of [
    [0, 0, 0, 1],
    [0, NaN, 1, 1],
    [Infinity, 0, 1, 1],
    [0, 0, 1],
    [0, 0, 1e20, 1],
  ])
    assert.equal(validCamera(box), false);
});
function frameSetup() {
  let box = [-2, -3, 10, 20],
    sheet = {
      id: 's',
      number: '1',
      title: 'Sheet',
      view: 'v',
      width: '100',
      height: '100',
      paper_x: '0',
      paper_y: '0',
      source_x: '0',
      source_y: '0',
      numerator: '1',
      denominator: '1',
    };
  const calls = [];
  const editor = { camera: () => [...box], restoreCamera: (b) => calls.push([...b]) };
  const cameras = new EditorCameras({
    drawing: editor,
    paper: {
      get sheet() {
        return sheet;
      },
    },
    template: editor,
    symbol: editor,
  });
  const snapshot = {
    project_id: 'project',
    project_handle: 'epoch',
    path: '/file.ecad',
    revision: { epoch: 'e', sequence: '1' },
  };
  return {
    cameras,
    snapshot,
    sheet,
    calls,
    set: (b) => {
      box = b;
    },
  };
}
test('camera scopes distinguish copied files, sheets and definitions while layout compatibility detects source transforms', () => {
  const h = frameSetup(),
    first = h.cameras.capture(h.snapshot);
  const reloaded = h.cameras.capture({
    ...h.snapshot,
    project_handle: 'reopened',
    revision: { epoch: 'new', sequence: '0' },
  });
  assert.equal(reloaded.scope, first.scope);
  assert.notEqual(reloaded.stamp, first.stamp);
  assert.notEqual(h.cameras.capture({ ...h.snapshot, path: '/copy.ecad' }).scope, first.scope);
  h.sheet.numerator = '2';
  const changed = h.cameras.capture(h.snapshot);
  assert.equal(changed.scope, first.scope);
  assert.notEqual(changed.compatibility, first.compatibility);
  const symbol = h.cameras.capture({
    ...h.snapshot,
    symbol_editor: { definition: 'd', name: 'Symbol', revision: { epoch: 'sd', sequence: '1' } },
  });
  assert.notEqual(symbol.scope, first.scope);
  assert.notEqual(
    h.cameras.capture({ ...h.snapshot, symbol_editor: { definition: 'other', name: 'Symbol' } })
      .scope,
    symbol.scope,
  );
});
test('camera restore delegates to the active editor without document writes and rejects invalid boxes', () => {
  const h = frameSetup();
  for (const extra of [
    {},
    { symbol_editor: { definition: 'd' } },
    { template_editor: { definition: 't' } },
  ])
    h.cameras.restore({ ...h.snapshot, ...extra }, [0, 0, 50, 30]);
  assert.equal(h.calls.length, 3);
  assert.throws(() => h.cameras.restore(h.snapshot, [0, 0, -1, 1]));
});

class Node {
  children = [];
  attributes = {};
  listeners = {};
  value = '';
  open = false;
  disabled = false;
  hidden = false;
  constructor(tag, text = '') {
    this.tag = tag;
    this.textContent = text;
  }
  setAttribute(k, v) {
    this.attributes[k] = v;
  }
  addEventListener(k, fn) {
    (this.listeners[k] ??= []).push(fn);
  }
  append(...children) {
    this.children.push(...children);
    if (this.tag === 'select' && !this.value) this.value = this.children[0]?.value ?? '';
  }
  replaceChildren(...children) {
    this.children = [];
    this.value = '';
    this.append(...children);
  }
  get options() {
    return this.children;
  }
  showModal() {
    this.open = true;
  }
  close() {
    this.open = false;
    this.emit('close');
  }
  focus() {}
  emit(k) {
    for (const fn of this.listeners[k] ?? []) fn({});
  }
  click() {
    this.emit('click');
  }
}
const document = { body: new Node('body') };
const { NamedViewsDialog } = await compile(
  'named-views-dialog',
  {
    '../shared/controls/ui': {
      element: (tag, cls, text) => new Node(tag, text),
      closeButton: (label = 'Close') => new Node('button', label),
    },
    '../shared/controls/dialog-frame': { dialogFrame: () => {} },
    './camera-views-store': storeModule,
  },
  { document, window: { addEventListener() {} }, HTMLButtonElement: Node },
);
const descendants = (n) => [n, ...n.children.flatMap(descendants)];
test('named-view callbacks preserve storage and camera after pending input, changed documents, foreign editors and close', () => {
  for (const change of ['pending', 'revision', 'foreign', 'close']) {
    const memory = storage(),
      store = new CameraViewsStore(memory),
      restored = [];
    let frame = {
        scope: 'editor',
        compatibility: 'layout',
        label: 'Sheet',
        box: [0, 0, 100, 60],
        stamp: 'captured',
      },
      blocked = false;
    const dialog = new NamedViewsDialog(
      {
        snapshot: () => ({}),
        cameras: { capture: () => ({ ...frame }), restore: (s, b) => restored.push(b) },
        blocked: () => blocked,
        changed() {},
        status() {},
      },
      store,
    );
    dialog.open();
    const root = document.body.children.at(-1),
      all = descendants(root),
      name = all.find((n) => n.attributes['aria-label'] === 'View name');
    name.value = 'Saved';
    name.emit('input');
    all.find((n) => n.textContent === 'Save current camera').click();
    const before = memory.raw();
    if (change === 'pending') blocked = true;
    if (change === 'revision') frame = { ...frame, stamp: 'changed' };
    if (change === 'foreign') frame = { ...frame, scope: 'other', stamp: 'foreign' };
    if (change === 'close') root.close();
    dialog.sync();
    for (const label of [
      'Restore view',
      'Save current camera',
      'Delete view',
      'Reset unsupported named views',
    ])
      all.find((n) => n.textContent === label).click();
    assert.equal(restored.length, 0, change);
    assert.equal(memory.raw(), before, change);
  }
});
