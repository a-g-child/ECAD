/** Palette mode, lifetime, keyboard and session-recency behavior without native services. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import vm from 'node:vm';
import ts from 'typescript';
const document = { activeElement: null };
class Node {
  children = [];
  listeners = {};
  attributes = {};
  dataset = {};
  value = '';
  hidden = false;
  disabled = false;
  className = '';
  textContent = '';
  parentElement = null;
  classList = { toggle: () => {}, add: () => {} };
  open = false;
  constructor(tag, text) {
    this.tag = tag;
    this.textContent = text;
  }
  append(...children) {
    for (const child of children) {
      child.parentElement = this;
      this.children.push(child);
    }
  }
  replaceChildren(...children) {
    this.children = [];
    this.append(...children);
    if (this.tag === 'select') this.value = children[0]?.value ?? '';
  }
  setAttribute(key, value) {
    this.attributes[key] = value;
  }
  getAttribute(key) {
    return this.attributes[key];
  }
  addEventListener(key, callback) {
    (this.listeners[key] ??= []).push(callback);
  }
  emit(key, event = {}) {
    for (const callback of this.listeners[key] ?? []) callback({ target: this, ...event });
  }
  before(node) {
    this.insert(node, 0);
  }
  after(node) {
    this.insert(node, 1);
  }
  insert(node, offset) {
    node.parentElement = this.parentElement;
    const items = this.parentElement.children;
    items.splice(items.indexOf(this) + offset, 0, node);
  }
  showModal() {
    this.open = true;
  }
  close() {
    this.open = false;
  }
  click() {
    if (!this.disabled) this.emit('click');
  }
  matches(selector) {
    return selector === 'input[type="radio"]' && this.tag === 'input' && this.type === 'radio';
  }
  querySelectorAll(selector) {
    return all(this).filter(
      (n) => n !== this && n.tag === 'button' && (!selector.includes(':not') || !n.disabled),
    );
  }
  focus() {
    document.activeElement = this;
  }
  querySelector(selector) {
    return all(this).find((node) => node !== this && node.tag === selector) ?? null;
  }
}
const all = (root) => [root, ...root.children.flatMap(all)];
const find = (root, cls) => all(root).find((node) => node.className.split(' ').includes(cls));
const ui = {
  element: (tag, cls = '', text = '') => {
    const node = new Node(tag, text);
    node.className = cls;
    return node;
  },
};
async function compile(file, imports = {}) {
  const exports = {};
  vm.runInNewContext(
    ts.transpileModule(await readFile(new URL(`../src/${file}.ts`, import.meta.url), 'utf8'), {
      compilerOptions: { module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2022 },
    }).outputText,
    { exports, document, structuredClone, require: (name) => imports[name] },
  );
  return exports;
}
const design = await compile('workspace/design-search');
const commands = await compile('workspace/command-search', {
  './ribbon-definitions': { ribbonDefinitions: [] },
  './menu-definitions': { workspaceMenus: [] },
});
const segmented = await compile('shared/controls/segmented-choice', { './ui': ui });
const { CommandPalette } = await compile('workspace/command-palette', {
  '../shared/controls/ui': ui,
  './action-controls': { actionReason: (s) => s ?? 'Unavailable' },
  './command-search': commands,
  './design-search': design,
  '../shared/controls/segmented-choice': segmented,
});
const objects = [
  {
    category: 'device',
    target: { kind: 'object', target: { kind: 'device', id: 'd1' } },
    label: '-Same',
    context: 'Left',
    terms: [],
  },
  {
    category: 'device',
    target: { kind: 'object', target: { kind: 'device', id: 'd2' } },
    label: '-Same',
    context: 'Right',
    terms: [],
  },
  {
    category: 'sheet',
    target: { kind: 'sheet', id: 's1' },
    label: 'S1 · Drawing',
    context: 'Document',
    terms: [],
  },
];
function setup() {
  let context = {
    revision: { epoch: 'e', sequence: '1' },
    view: 'v',
    sheet: 's',
    selection: [],
    focus: 'canvas',
  };
  let snapshot = {
    project_handle: 'p',
    revision: context.revision,
    design_search: objects,
    actions: ['Alpha', 'Beta', 'Foo'].map((label) => ({
      id: label.toLowerCase(),
      label,
      enabled: true,
      shortcuts: [],
      description: 'Registered operation',
    })),
  };
  let reason = '';
  const actions = [],
    navigated = [];
  const shell = {
    palette: new Node('dialog'),
    search: new Node('input'),
    results: new Node('div'),
  };
  shell.palette.append(shell.search, shell.results);
  const palette = new CommandPalette(shell, {
    snapshot: () => snapshot,
    context: () => context,
    available: (id, enabled) => enabled,
    navigationReason: () => reason,
    action: (id, captured) => actions.push({ id, captured }),
    navigate: async (row, captured) => navigated.push({ row, captured }),
  });
  return {
    palette,
    shell,
    actions,
    navigated,
    buttons: () => all(shell.results).filter((n) => n.tag === 'button'),
    set: (patch) => {
      if (patch.context) context = patch.context;
      if (patch.snapshot) snapshot = patch.snapshot;
      if ('reason' in patch) reason = patch.reason;
    },
    snapshot: () => snapshot,
    context: () => context,
  };
}
function enter(f, repeat = false) {
  let prevented = false;
  f.palette.key({
    key: 'Enter',
    target: f.shell.search,
    repeat,
    preventDefault() {
      prevented = true;
    },
  });
  return prevented;
}
test('recent command choices are bounded session presentation and a disabled top result never falls through', () => {
  const f = setup();
  f.palette.open();
  f.shell.search.value = 'foo';
  f.palette.render();
  f.buttons()[0].click();
  assert.equal(f.actions[0].id, 'foo');
  f.palette.open();
  assert.equal(f.buttons()[0].dataset.command, 'foo');
  assert.equal(f.buttons().length, 3);
  assert.ok(all(f.shell.results).some((n) => n.textContent === 'Recently chosen · this session'));
  f.shell.palette.close();
  f.snapshot().actions.find((r) => r.id === 'foo').enabled = false;
  f.palette.open();
  assert.equal(f.buttons()[0].disabled, true);
  enter(f);
  assert.equal(f.actions.length, 1);
  assert.equal(f.shell.palette.open, true);
  const fresh = setup();
  fresh.palette.open();
  assert.equal(fresh.buttons()[0].dataset.command, 'alpha');
  for (let index = 0; index < 10; index++)
    f.snapshot().actions.push({
      id: `c${index}`,
      label: `C${index}`,
      enabled: true,
      shortcuts: [],
    });
  for (let index = 0; index < 10; index++) {
    f.shell.palette.close();
    f.palette.open();
    f.shell.search.value = `c${index}`;
    f.palette.render();
    f.buttons()[0].click();
  }
  f.palette.open();
  assert.deepEqual(
    f
      .buttons()
      .slice(0, 8)
      .map((n) => n.dataset.command),
    ['c9', 'c8', 'c7', 'c6', 'c5', 'c4', 'c3', 'c2'],
  );
  assert.equal(f.buttons().length, 13);
});
test('design search keeps IME/native mode keys, rejects old row lifetimes and passes an exact captured target', () => {
  const f = setup();
  f.palette.open();
  f.palette.mode.value = 'objects';
  f.palette.render();
  assert.equal(f.shell.search.getAttribute('aria-label'), 'Search design objects');
  assert.equal(f.buttons().length, 3);
  const old = f.buttons()[0];
  f.shell.search.value = '-same';
  f.shell.search.emit('input');
  old.click();
  assert.equal(f.navigated.length, 0);
  f.shell.search.emit('compositionstart');
  f.buttons()[0].click();
  enter(f);
  assert.equal(f.navigated.length, 0);
  let prevented = false;
  f.shell.palette.emit('cancel', {
    preventDefault() {
      prevented = true;
    },
  });
  assert.equal(prevented, true);
  f.shell.search.emit('compositionend');
  enter(f, true);
  assert.equal(f.navigated.length, 0);
  const radio = all(f.palette.mode.root).find((n) => n.type === 'radio');
  f.palette.key({
    key: 'ArrowDown',
    target: radio,
    preventDefault() {
      assert.fail('Native radio owns arrows');
    },
  });
  f.buttons()[1].click();
  assert.equal(f.navigated[0].row.target.target.id, 'd2');
  assert.equal(f.navigated[0].captured.project, 'p');
  assert.deepEqual(f.navigated[0].captured.context.selection, []);
  assert.equal(f.actions.length, 0);
  f.palette.open();
  old.click();
  assert.equal(f.navigated.length, 1);
});
test('stale or pending project results stay visible with a reason and cannot silently recapture newer targets', () => {
  const f = setup();
  f.palette.open();
  f.palette.mode.value = 'objects';
  f.palette.render();
  const chosen = f.buttons()[0];
  f.set({
    context: { ...f.context(), revision: { epoch: 'e', sequence: '2' } },
    snapshot: { ...f.snapshot(), revision: { epoch: 'e', sequence: '2' } },
  });
  chosen.click();
  assert.equal(f.navigated.length, 0);
  assert.equal(f.shell.palette.open, true);
  assert.ok(f.buttons().every((n) => n.disabled));
  assert.match(f.palette.summary.textContent, /Close and reopen/);
  f.shell.palette.close();
  f.palette.open();
  f.palette.mode.value = 'objects';
  f.set({ reason: 'Finish pending input' });
  f.palette.render();
  assert.ok(f.buttons().every((n) => n.disabled));
  assert.equal(f.palette.summary.textContent, 'Finish pending input');
  const unsupported = setup();
  delete unsupported.snapshot().design_search;
  unsupported.palette.open();
  unsupported.palette.mode.value = 'objects';
  unsupported.palette.render();
  assert.match(unsupported.palette.summary.textContent, /search data is unavailable/);
});
test('command rows retain their original context and detached callbacks cannot acquire a later opening', () => {
  const f = setup();
  f.palette.open();
  f.shell.search.value = 'foo';
  f.palette.render();
  const command = f.buttons()[0],
    original = structuredClone(f.context());
  f.set({ context: { ...f.context(), selection: [{ kind: 'device', id: 'other' }] } });
  command.click();
  assert.deepEqual(f.actions[0].captured, original);
  f.palette.open();
  command.click();
  assert.equal(f.actions.length, 1);
});

test('grouped design results keep an exact wire number ahead of incidental ID matches', () => {
  const f = setup();
  f.snapshot().design_search = [
    {
      category: 'device',
      target: {
        kind: 'object',
        target: { kind: 'device', id: '00000000000000000000000000000007' },
      },
      label: 'Other device',
      context: 'Project',
      terms: [],
    },
    {
      category: 'wire',
      target: { kind: 'object', target: { kind: 'conductor', id: 'w' } },
      label: 'Wire 0007',
      context: 'A → B',
      terms: ['0007'],
    },
  ];
  f.palette.open();
  f.palette.mode.value = 'objects';
  f.shell.search.value = '0007';
  f.palette.render();
  assert.equal(f.buttons()[0].dataset.designResult, 'conductor:w');
  enter(f);
  assert.equal(f.navigated[0].row.target.target.kind, 'conductor');
});
