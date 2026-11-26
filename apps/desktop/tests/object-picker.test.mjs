/** Identity ambiguity, stale proposals and cancellation without browser/native services. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import vm from 'node:vm';
import ts from 'typescript';
const keyOf = (target) => `${target.kind}:${target.id}`;
let pointModule;
const compile = async (name, globals = {}) => {
  const exports = {};
  const source = await readFile(new URL(`../src/workspace/${name}.ts`, import.meta.url), 'utf8');
  vm.runInNewContext(
    ts.transpileModule(source, {
      compilerOptions: { module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2022 },
    }).outputText,
    {
      exports,
      structuredClone,
      Set,
      Map,
      innerWidth: 960,
      innerHeight: 640,
      require: (name) =>
        name.endsWith('selection-pick-point')
          ? pointModule
          : name.endsWith('types')
            ? { keyOf }
            : { element: (tag, cls, text) => new Node(tag, text) },
      ...globals,
    },
  );
  return exports;
};
pointModule = await compile('selection-pick-point');
const { linkedKeys } = await compile('linked-highlight');
const target = (kind, id) => ({ kind, id });
const links = [
  {
    drawing: target('anchor', 'a'),
    sources: [target('terminal', 't'), target('device', 'd')],
    view: 'v',
  },
  {
    drawing: target('anchor', 'b'),
    sources: [target('terminal', 'u'), target('device', 'd')],
    view: 'v',
  },
  { drawing: target('symbol', 's'), sources: [target('device', 'd')], view: 'other' },
];
test('highlighting a representation does not transitively highlight its siblings or another view', () => {
  assert.deepEqual([...linkedKeys('anchor:a', 'v', links)], ['anchor:a', 'terminal:t', 'device:d']);
  assert.deepEqual([...linkedKeys('device:d', 'v', links)], ['device:d', 'anchor:a', 'anchor:b']);
  assert.deepEqual([...linkedKeys('terminal:t', 'v', links)], ['terminal:t', 'anchor:a']);
  assert.deepEqual([...linkedKeys('label:a', 'v', links)], ['label:a']);
});
class Node {
  classes = new Set();
  classList = {
    toggle: (name, enabled) => (enabled ? this.classes.add(name) : this.classes.delete(name)),
  };
  listeners = {};
  children = [];
  dataset = {};
  style = {};
  attributes = {};
  open = false;
  checked = false;
  constructor(tag, text) {
    this.tag = tag;
    this.textContent = text;
  }
  addEventListener(name, callback) {
    (this.listeners[name] ??= []).push(callback);
  }
  emit(name, event = {}) {
    for (const callback of this.listeners[name] ?? []) callback({ target: this, ...event });
  }
  setAttribute(name, value) {
    this.attributes[name] = value;
  }
  getAttribute(name) {
    return this.attributes[name];
  }
  append(...nodes) {
    this.children.push(...nodes);
  }
  replaceChildren(...nodes) {
    this.children = nodes;
  }
  contains(node) {
    return node === this || this.children.some((child) => child.contains(node));
  }
  closest() {
    return this.dataset.object ? this : null;
  }
  getBoundingClientRect() {
    return { x: 0, y: 0, width: 960, height: 640 };
  }
  querySelectorAll(selector) {
    if (selector === '[data-object]') return this.children.filter((child) => child.dataset.object);
    return this.children.filter((child) => child.tag === 'button' && child.dataset.candidate);
  }
  querySelector() {
    return this.children.find((child) => child.tag === 'button');
  }
  showModal() {
    this.open = true;
  }
  close() {
    this.open = false;
    this.emit('close');
  }
  focus() {
    this.emit('focus');
  }
}
async function setup({ pointed = true } = {}) {
  let context = {
    revision: { epoch: 'e', sequence: '1' },
    view: 'v',
    sheet: 's',
    selection: [],
    focus: 'canvas',
  };
  let blocked = false;
  const svg = new Node('svg'),
    app = new Node('app'),
    canvas = new Node('main');
  svg.attributes.viewBox = '0 0 100 100';
  const a = new Node('g'),
    b = new Node('g');
  a.dataset.object = 'anchor:a';
  b.dataset.object = 'route:b';
  svg.append(a, b);
  let hits = [a, b, svg];
  let hitTest = () => hits;
  const selected = [],
    choices = [],
    previews = [],
    messages = [];
  const rows = [
    { target: target('anchor', 'a'), view: 'v', label: 'Same name' },
    { target: target('route', 'b'), view: 'v', label: 'Same name' },
    { target: target('label', 'hidden'), view: 'other', label: 'Same name' },
    { target: target('label', 'c'), view: 'v', label: 'Third' },
  ];
  const { ObjectPicker, pickRows } = await compile('object-picker', {
    window: new Node('window'),
    document: { elementsFromPoint: (x, y) => hitTest(x, y), activeElement: null },
  });
  const picker = new ObjectPicker({
    shell: { svg, app, canvas },
    context: () => context,
    rows: () => rows,
    blocked: () => blocked,
    preview: (row) => previews.push(row),
    choose: async (row, add, expected, baseline) => {
      choices.push({ row, add, expected, baseline });
      selected.push(row);
    },
    changed: () => {},
    status: (message) => messages.push(message),
  });
  if (pointed) picker.contextAt({ clientX: 100, clientY: 100, target: svg });
  const reply = () => ({ revision: context.revision, view: context.view, sheet: context.sheet });
  const dialog = app.children[0];
  dialog.getBoundingClientRect = () => ({ x: 0, y: 0, width: 320, height: 200 });
  return {
    picker,
    pickRows,
    rows,
    svg,
    dialog,
    selected,
    choices,
    previews,
    messages,
    get context() {
      return context;
    },
    a,
    b,
    hitTest: (callback) => {
      hitTest = callback;
    },
    select: (targets) => {
      context = { ...context, selection: targets };
    },
    forgetPointer: () => {
      picker.contextAt({ clientX: 0, clientY: 0 });
    },
    reply,
    block: () => {
      blocked = true;
    },
    change: () => {
      context = { ...context, revision: { epoch: 'e', sequence: '2' } };
    },
    obscure: () => {
      hits = [new Node('panel'), a, b, svg];
    },
  };
}
test('candidate lists deduplicate glyph hits, preserve hit order and exclude hidden views', async () => {
  const h = await setup();
  assert.deepEqual(
    Array.from(
      h.pickRows(['route:b', 'anchor:a', 'route:b', 'label:hidden', 'missing'], h.rows, 'v'),
      (row) => keyOf(row.target),
    ),
    ['route:b', 'anchor:a'],
  );
});
test('preview and Escape-style cancellation leave selection unchanged; explicit choice retains exact identity', async () => {
  const h = await setup();
  assert.equal(h.picker.prepare(h.context), true);
  h.picker.open(h.reply());
  assert.equal(h.picker.active, true);
  assert.deepEqual(h.selected, []);
  h.dialog.children[2].focus();
  assert.deepEqual(h.previews.at(-1), target('route', 'b'));
  h.dialog.close();
  assert.deepEqual(h.selected, []);
  assert.equal(h.previews.at(-1), null);
  assert.equal(h.picker.prepare(h.context), true);
  h.picker.open(h.reply());
  h.dialog.children[2].emit('click');
  assert.deepEqual(h.selected, [target('route', 'b')]);
});
test('delayed replies and viewport changes reject the captured list rather than retargeting', async () => {
  for (const change of ['revision', 'viewport']) {
    const h = await setup();
    assert.equal(h.picker.prepare(h.context), true);
    const reply = h.reply();
    if (change === 'revision') h.change();
    else h.svg.attributes.viewBox = '1 1 100 100';
    h.picker.open(reply);
    assert.equal(h.picker.active, false);
    assert.deepEqual(h.selected, []);
  }
  const h = await setup();
  h.picker.prepare(h.context);
  h.picker.open(h.reply());
  h.change();
  h.picker.sync();
  assert.equal(h.picker.active, false);
});
test('pending work and foreground panels block picking; menu capture survives menu overlay but not view changes', async () => {
  const pending = await setup();
  pending.block();
  assert.equal(pending.picker.prepare(pending.context), false);
  const panel = await setup();
  panel.obscure();
  assert.equal(panel.picker.prepare(panel.context), false);
  const menu = await setup();
  menu.obscure();
  menu.picker.fromMenu();
  assert.equal(menu.picker.prepare(menu.context), true);
  const stale = await setup();
  stale.svg.attributes.viewBox = '1 1 100 100';
  stale.picker.fromMenu();
  assert.equal(stale.picker.prepare(stale.context), false);
});

test('hover clears when blocked or leaving, and a new revision invalidates picker preview', async () => {
  const tree = new Node('nav'),
    svg = new Node('svg'),
    win = new Node('window');
  const anchor = new Node('g'),
    device = new Node('button');
  anchor.dataset.object = 'anchor:a';
  device.dataset.object = 'device:d';
  svg.append(anchor);
  tree.append(device);
  let blocked = false;
  let state = { revision: '1', view: 'v', sheet: 's', object_links: links };
  const { LinkedHighlight } = await compile('linked-highlight', { window: win, Element: Node });
  const highlighter = new LinkedHighlight({
    shell: { tree, svg },
    state: () => state,
    blocked: () => blocked,
  });
  highlighter.refresh();
  svg.emit('pointerover', { target: anchor });
  assert.equal(anchor.classes.has('linked-highlight'), true);
  assert.equal(device.classes.has('linked-highlight'), true);
  svg.emit('pointerleave');
  assert.equal(anchor.classes.has('linked-highlight'), false);
  tree.emit('pointerover', { target: device });
  blocked = true;
  highlighter.refresh();
  assert.equal(device.classes.has('linked-highlight'), false);
  highlighter.preview(target('anchor', 'a'));
  assert.equal(anchor.classes.has('linked-highlight'), true);
  state = { ...state, revision: '2' };
  highlighter.refresh();
  assert.equal(anchor.classes.has('linked-highlight'), false);
});

test('keyboard picking works from a selected drawing without any pointer history', async () => {
  const h = await setup({ pointed: false });
  h.select([target('anchor', 'a')]);
  h.picker.contextAt({ clientX: 0, clientY: 0 });
  h.picker.fromMenu();
  assert.equal(h.picker.prepare(h.context), true);
  h.picker.open(h.reply());
  assert.equal(h.picker.active, true);
  assert.equal(h.dialog.children[2].dataset.candidate, 'route:b');
  h.dialog.close();
  assert.deepEqual(h.selected, []);
});
test('keyboard picking samples the actual stroke instead of guessing the centre of a bent path', async () => {
  const h = await setup({ pointed: false });
  h.select([target('route', 'b')]);
  const geometry = {
    getTotalLength: () => 100,
    getPointAtLength: () => ({ x: 10, y: 0 }),
    getScreenCTM: () => ({ a: 2, b: 0, c: 0, d: 2, e: 5, f: 8 }),
  };
  h.b.querySelectorAll = () => [geometry];
  h.b.getBoundingClientRect = () => ({ x: 0, y: 0, width: 100, height: 100 });
  h.hitTest((x, y) => (x === 25 && y === 8 ? [h.a, h.b, h.svg] : [h.a, h.svg]));
  assert.equal(h.picker.prepare(h.context), true);
  h.picker.open(h.reply());
  assert.equal(h.dialog.children[2].dataset.candidate, 'route:b');
  assert.equal(h.dialog.style.left, '37px');
});
test('the best visible sample preserves real overlap order and excludes objects found only in empty bounds', async () => {
  const h = await setup({ pointed: false });
  h.select([target('anchor', 'a')]);
  h.a.getBoundingClientRect = () => ({ x: 0, y: 0, width: 100, height: 100 });
  h.hitTest((x, y) =>
    x === 50 && y === 50 ? [h.a, h.svg] : x === 25 && y === 50 ? [h.b, h.a, h.svg] : [h.b, h.svg],
  );
  assert.equal(h.picker.prepare(h.context), true);
  h.picker.open(h.reply());
  assert.equal(h.dialog.children[1].dataset.candidate, 'route:b');
  assert.equal(h.dialog.children[2].dataset.candidate, 'anchor:a');
});
test('covered or offscreen selected objects are rejected without falling back to an old cursor point', async () => {
  const h = await setup();
  h.select([target('anchor', 'a')]);
  h.obscure();
  assert.equal(h.picker.prepare(h.context), false);
  const offscreen = await setup();
  offscreen.select([target('anchor', 'a')]);
  offscreen.a.getBoundingClientRect = () => ({ x: -2000, y: 0, width: 100, height: 100 });
  offscreen.hitTest((x) => (x < 0 ? [] : [offscreen.a, offscreen.b, offscreen.svg]));
  assert.equal(offscreen.picker.prepare(offscreen.context), false);
  assert.deepEqual(offscreen.selected, []);
});
test('pointer fallback expires after camera/revision changes and selected-object proposals retain their original anchor', async () => {
  for (const change of ['camera', 'revision']) {
    const h = await setup();
    if (change === 'camera') h.svg.attributes.viewBox = '1 1 100 100';
    else h.change();
    assert.equal(h.picker.prepare(h.context), false);
  }
  const h = await setup({ pointed: false });
  h.select([target('anchor', 'a')]);
  assert.equal(h.picker.prepare(h.context), true);
  h.select([target('route', 'b')]);
  h.picker.open(h.reply());
  assert.equal(h.picker.active, false);
  h.select([target('anchor', 'a')]);
  h.picker.prepare(h.context);
  h.picker.open(h.reply());
  h.select([target('route', 'b')]);
  h.picker.sync();
  assert.equal(h.picker.active, false);
});
test('geometry sampling is bounded, transforms into client pixels and tolerates unavailable geometry', () => {
  const geometry = {
    getTotalLength: () => 8,
    getPointAtLength: (at) => ({ x: at, y: 2 }),
    getScreenCTM: () => ({ a: 2, b: 0, c: 0, d: 3, e: 10, f: -4 }),
  };
  const group = {
    querySelectorAll: () => Array(1000).fill(geometry),
    getBoundingClientRect: () => ({ x: 0, y: 0, width: 10, height: 20 }),
  };
  const points = Array.from(pointModule.selectionPickPoints(group));
  assert.equal(points.length, 129);
  assert.equal(points[0].clientX, 18);
  assert.equal(points[0].clientY, 2);
  group.querySelectorAll = () => [
    {
      getTotalLength: () => {
        throw new Error('unmounted');
      },
      getPointAtLength: () => {},
    },
  ];
  assert.equal(Array.from(pointModule.selectionPickPoints(group)).length, 9);
});

test('Add uses the original selection from before context-menu preselection and retains the guarded current context', async () => {
  const h = await setup();
  h.select([target('anchor', 'a'), target('label', 'c')]);
  h.picker.contextAt({ clientX: 100, clientY: 100, target: h.svg });
  h.select([target('route', 'b')]);
  h.picker.fromMenu();
  assert.equal(h.picker.prepare(h.context), true);
  h.picker.open(h.reply());
  const label = h.dialog.children.find((node) => node.tag === 'label');
  label.children[0].checked = true;
  h.dialog.children[1].emit('click');
  assert.equal(h.choices[0].add, true);
  assert.deepEqual(h.choices[0].baseline, [target('anchor', 'a'), target('label', 'c')]);
  assert.deepEqual(h.choices[0].expected.selection, [target('route', 'b')]);
});
test('Shift-click and Shift+Enter add once while composing/repeated keys and cancelled choices do not select', async () => {
  for (const mode of ['pointer', 'keyboard']) {
    const h = await setup();
    h.picker.prepare(h.context);
    h.picker.open(h.reply());
    if (mode === 'pointer') h.dialog.children[2].emit('click', { shiftKey: true });
    else {
      const key = {
        key: 'Enter',
        shiftKey: true,
        preventDefault: () => {},
        stopPropagation: () => {},
      };
      h.dialog.children[2].emit('keydown', { ...key, isComposing: true });
      h.dialog.children[2].emit('keydown', { ...key, repeat: true });
      assert.equal(h.choices.length, 0);
      h.dialog.children[2].emit('keydown', key);
    }
    assert.equal(h.choices.length, 1);
    assert.equal(h.choices[0].add, true);
    h.dialog.children[2].emit('click', { shiftKey: true });
    assert.equal(h.choices.length, 1);
  }
  const h = await setup();
  h.picker.prepare(h.context);
  h.picker.open(h.reply());
  h.dialog.children.find((node) => node.tag === 'label').children[0].checked = true;
  h.dialog.close();
  assert.deepEqual(h.choices, []);
});
test('changing selection invalidates a pointer proposal before its reply or before Add can run', async () => {
  const h = await setup();
  h.select([target('anchor', 'a')]);
  h.picker.prepare(h.context);
  h.select([target('route', 'b')]);
  h.picker.open(h.reply());
  assert.equal(h.picker.active, false);
  h.picker.contextAt({ clientX: 100, clientY: 100, target: h.svg });
  h.picker.fromMenu();
  h.picker.prepare(h.context);
  h.picker.open(h.reply());
  h.select([target('anchor', 'a')]);
  h.dialog.children[1].emit('click', { shiftKey: true });
  assert.deepEqual(h.choices, []);
  assert.equal(h.picker.active, false);
});
