/** Captured menu delivery/failure tests independent of the native browser launcher. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import vm from 'node:vm';
import ts from 'typescript';
const compile = async (file, imports = {}) => {
  const source = await readFile(new URL(`../src/workspace/${file}.ts`, import.meta.url), 'utf8');
  const exports = {};
  vm.runInNewContext(
    ts.transpileModule(source, { compilerOptions: { module: ts.ModuleKind.CommonJS } }).outputText,
    {
      exports,
      require: (name) => imports[name],
      structuredClone,
      innerWidth: 960,
      innerHeight: 640,
      document: { activeElement: null },
    },
  );
  return exports;
};
const policy = await compile('electrical-context-actions');
class Node {
  children = [];
  listeners = {};
  dataset = {};
  style = {};
  attributes = {};
  open = false;
  disabled = false;
  focuses = 0;
  constructor(tag) {
    this.tag = tag;
  }
  setAttribute(name, value) {
    this.attributes[name] = value;
  }
  addEventListener(name, fn) {
    (this.listeners[name] ??= []).push(fn);
  }
  emit(name) {
    for (const fn of this.listeners[name] ?? []) fn({ target: this });
  }
  append(...nodes) {
    this.children.push(...nodes);
  }
  replaceChildren(...nodes) {
    this.children = nodes;
  }
  showModal() {
    this.open = true;
  }
  close() {
    this.open = false;
    this.emit('close');
  }
  focus() {
    this.focuses++;
  }
  getBoundingClientRect() {
    return { width: 240, height: 160 };
  }
  querySelectorAll() {
    return this.children.filter((node) => node.tag === 'button' && !node.disabled);
  }
  querySelector() {
    return this.querySelectorAll()[0];
  }
}
const { ElectricalContextMenu } = await compile('electrical-context-menu', {
  '../bridge/types': { keyOf: (t) => `${t.kind}:${t.id}` },
  '../shared/controls/ui': { element: (tag) => new Node(tag) },
  './menu-entry': {
    menuEntry: (label, id) => {
      const n = new Node('button');
      n.dataset.action = id;
      return n;
    },
  },
  './electrical-context-actions': policy,
});
function fixture() {
  const app = new Node('main'),
    tree = new Node('nav'),
    canvas = new Node('div');
  let context = {
    revision: { epoch: 'project', sequence: '1' },
    selection: [],
    view: 'view',
    sheet: 'sheet',
    focus: 'tree',
  };
  const calls = [],
    messages = [];
  const owner = {
    shell: { app, tree, canvas },
    context: () => context,
    choose: async (target) => {
      context = { ...context, selection: [target] };
    },
    blocked: () => false,
    label: (target) => target.kind,
    dispatch: (id, captured) => calls.push({ id, captured }),
    changed: () => {
      for (const n of app.children[0].children) n.disabled = false;
    },
    status: (text) => messages.push(text),
  };
  const menu = new ElectricalContextMenu(owner);
  return {
    menu,
    owner,
    calls,
    messages,
    canvas,
    dialog: app.children[0],
    get context() {
      return context;
    },
    set context(value) {
      context = value;
    },
  };
}
const at = { clientX: 800, clientY: 600 };
test('electrical menu dispatches its deep-captured identity/revision without rebasing or stealing focus', async () => {
  const f = fixture(),
    target = { kind: 'device', id: 'device-1' };
  await f.menu.open(at, target);
  assert.equal(f.menu.active, true);
  assert.equal(f.dialog.attributes['aria-label'], 'Electrical object actions');
  f.context = {
    ...f.context,
    revision: { epoch: 'project', sequence: '2' },
    selection: [{ kind: 'device', id: 'device-2' }],
  };
  target.id = 'mutated-input';
  f.dialog.children
    .find((n) => n.dataset.action === 'project.manufacturer_parts.edit')
    .emit('click');
  assert.equal(f.menu.active, false);
  assert.equal(f.calls.length, 1);
  assert.deepEqual(f.calls[0], {
    id: 'project.manufacturer_parts.edit',
    captured: {
      revision: { epoch: 'project', sequence: '1' },
      selection: [{ kind: 'device', id: 'device-1' }],
      view: 'view',
      sheet: 'sheet',
      focus: 'tree',
    },
  });
  assert.equal(f.canvas.focuses, 0);
});
test('electrical menu rejects a changed revision during asynchronous target selection', async () => {
  const f = fixture();
  let finish;
  f.owner.choose = (target) =>
    new Promise((resolve) => {
      finish = () => {
        f.context = {
          ...f.context,
          revision: { epoch: 'project', sequence: '2' },
          selection: [target],
        };
        resolve();
      };
    });
  const opening = f.menu.open(at, { kind: 'device', id: 'device-1' });
  finish();
  await opening;
  assert.equal(f.menu.active, false);
  assert.equal(f.calls.length, 0);
});
test('electrical menu preserves unfinished work and rejects a target the selection guard did not accept', async () => {
  const f = fixture();
  f.owner.blocked = () => true;
  let chosen = false;
  f.owner.choose = async () => {
    chosen = true;
  };
  await f.menu.open(at, { kind: 'device', id: 'device-1' });
  assert.equal(chosen, false);
  assert.equal(f.menu.active, false);
  assert.match(f.messages[0], /Finish or cancel/);
  f.owner.blocked = () => false;
  await f.menu.open(at, { kind: 'device', id: 'device-1' });
  assert.equal(f.menu.active, false);
  assert.equal(f.calls.length, 0);
});
test('electrical menu cancellation restores focus without dispatching an action', async () => {
  const f = fixture();
  await f.menu.open(at, { kind: 'cable', id: 'cable-1' });
  f.dialog.close();
  assert.equal(f.canvas.focuses, 1);
  assert.equal(f.calls.length, 0);
});

test('canvas context uses canvas focus and cancellation returns to the canvas even with a matching tree row', async () => {
  const f = fixture();
  const row = new Node('button');
  row.dataset.object = 'label:label-1';
  f.owner.shell.tree.append(row);
  await f.menu.open(at, { kind: 'label', id: 'label-1' }, 'canvas');
  assert.equal(f.dialog.attributes['aria-label'], 'Drawing object actions');
  f.dialog.close();
  assert.equal(f.canvas.focuses, 1);
  assert.equal(row.focuses, 0);
  await f.menu.open(at, { kind: 'label', id: 'label-1' }, 'canvas');
  f.dialog.children.find((n) => n.dataset.action === 'selection.find_in_explorer').emit('click');
  assert.equal(f.calls[0].captured.focus, 'canvas');
  assert.equal(f.canvas.focuses, 1);
});

test('right-clicking a selected canvas member preserves the whole group and exposes only group actions', async () => {
  const h = fixture();
  const a = { kind: 'label', id: 'a' },
    b = { kind: 'anchor', id: 'b' };
  h.context = { ...h.context, selection: [a, b] };
  h.owner.choose = async () => {
    throw new Error('The selected group must not be replaced');
  };
  await h.menu.open({ clientX: 20, clientY: 30 }, a, 'canvas');
  assert.equal(h.dialog.attributes['aria-label'], 'Drawing selection actions');
  assert.deepEqual(h.context.selection, [a, b]);
  assert.deepEqual(
    h.dialog.children.slice(1).map((row) => row.dataset.action),
    [
      'selection.properties',
      'drawing.selection.copy',
      'drawing.selection.paste',
      'drawing.selection.move',
      'drawing.selection.rotate',
      'drawing.selection.mirror',
      'drawing.selection.delete',
      'drawing.selection.remove_from_drawing',
      'drawing.selection.other',
    ],
  );
  h.dialog.children.find((row) => row.dataset.action === 'drawing.selection.move').emit('click');
  assert.deepEqual(h.calls[0].captured.selection, [a, b]);
  assert.equal(h.calls[0].captured.focus, 'canvas');
});
test('an unselected canvas target retains the single-object menu and cancelling a selected-group menu retains the group', async () => {
  const a = { kind: 'label', id: 'a' },
    b = { kind: 'label', id: 'b' },
    c = { kind: 'label', id: 'c' };
  const h = fixture();
  h.context = { ...h.context, selection: [a, b] };
  await h.menu.open({ clientX: 20, clientY: 30 }, c, 'canvas');
  assert.equal(h.dialog.attributes['aria-label'], 'Drawing object actions');
  assert.deepEqual(h.context.selection, [c]);
  h.dialog.close();
  h.context = { ...h.context, selection: [a, b] };
  await h.menu.open({ clientX: 20, clientY: 30 }, a, 'canvas');
  h.dialog.close();
  assert.deepEqual(h.context.selection, [a, b]);
  assert.deepEqual(h.calls, []);
  assert.ok(h.canvas.focuses > 0);
});

test('a mixed electrical explorer group retains its selection and offers whole-group Properties', async () => {
  const h = fixture();
  const selected = [
    { kind: 'device', id: 'd' },
    { kind: 'cable', id: 'c' },
  ];
  h.context = { ...h.context, selection: selected };
  h.owner.choose = async () => {
    throw new Error('Do not replace the group');
  };
  await h.menu.open({ clientX: 10, clientY: 10 }, selected[0], 'tree');
  assert.equal(h.dialog.attributes['aria-label'], 'Electrical selection actions');
  assert.deepEqual(
    h.dialog.children.slice(1).map((row) => row.dataset.action),
    ['selection.properties'],
  );
  h.dialog.children[1].emit('click');
  assert.deepEqual(h.calls[0].captured.selection, selected);
});
