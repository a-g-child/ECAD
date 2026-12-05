/** Real path/shape controllers and shared gestures against a bounded transport fixture. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import vm from 'node:vm';
import ts from 'typescript';
const doc = {
  activeElement: null,
  listeners: {},
  addEventListener(name, callback) {
    (this.listeners[name] ??= []).push(callback);
  },
  emit(name, event) {
    for (const callback of this.listeners[name] ?? []) callback(event);
  },
};
class Node {
  children = [];
  listeners = {};
  attributes = {};
  dataset = {};
  value = '';
  hidden = false;
  disabled = false;
  className = '';
  title = '';
  writes = 0;
  captured = new Set();
  classList = { toggle: () => {} };
  constructor(tag, text = '') {
    this.tag = tag;
    this.textContent = text;
  }
  set textContent(value) {
    this.content = value;
    this.writes++;
  }
  get textContent() {
    return this.content;
  }
  hasAttribute(name) {
    return Object.hasOwn(this.attributes,name);
  }
  closest() { return null; }
  setAttribute(name, value) {
    this.attributes[name] = value;
  }
  removeAttribute(name) {
    delete this.attributes[name];
  }
  getAttribute(name) {
    return this.attributes[name];
  }
  addEventListener(name, callback) {
    (this.listeners[name] ??= []).push(callback);
  }
  removeEventListener(name, callback) {
    this.listeners[name] = (this.listeners[name] ?? []).filter((fn) => fn !== callback);
  }
  emit(name, event = {}) {
    for (const callback of [...(this.listeners[name] ?? [])])
      callback({
        target: this,
        preventDefault: () => {},
        stopImmediatePropagation: () => {},
        ...event,
      });
  }
  append(...nodes) {
    this.children.push(...nodes);
  }
  querySelector() {
    return null;
  }
  focus() {
    doc.activeElement = this;
  }
  setPointerCapture(id) {
    this.captured.add(id);
  }
  hasPointerCapture(id) {
    return this.captured.has(id);
  }
  releasePointerCapture(id) {
    this.captured.delete(id);
  }
}
const nodes = (root) => [root, ...root.children.flatMap(nodes)];
const byClass = (root, name) =>
  nodes(root).find((node) => node.className.split(' ').includes(name));
const ui = {
  element: (tag, cls = '', text = '') => {
    const node = new Node(tag, text);
    node.className = cls;
    return node;
  },
};
const compile = async (file, imports = {}) => {
  const exports = {};
  const source = await readFile(new URL(`../src/${file}.ts`, import.meta.url), 'utf8');
  vm.runInNewContext(
    ts.transpileModule(source, {
      compilerOptions: { module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2022 },
    }).outputText,
    { exports, document: doc, window: new Node('window'), require: (name) => imports[name] },
  );
  return exports;
};
const panel = await compile('shared/tools/canvas-tool-panel', { '../controls/ui': ui });
const queue = await compile('shared/tools/preview-queue');
const gesture = await compile('shared/tools/two-point-tool', {
  '../controls/live-dimensions': {LiveDimensions: class {
    show() {}
    offsets() { return [null,null]; }
    close() {}
  }},
});
const keys = await compile('shared/tools/path-keys');
async function until(condition) {
  for (let turn = 0; turn < 150; turn++) {
    if (condition()) return;
    await Promise.resolve();
  }
  assert.fail('Tool did not reach expected state');
}
const context = {
  revision: { epoch: 'e', sequence: '1' },
  selection: [],
  view: 'v',
  sheet: 'sheet',
  focus: 'canvas',
};
async function setup(primitive = false) {
  let serial = 0,
    session = 0,
    draft = null,
    override = null,
    applied = 0,
    cancelled = 0;
  const requests = [],
    statuses = [],
    selected = [];
  const shell = {
    placement: new Node('section'),
    app: new Node('main'),
    canvas: new Node('main'),
    svg: new Node('svg'),
    sheets: new Node('select'),
    inspector: new Node('aside'),
  };
  const drawing = {
    movement: null,
    pathPreview: () => {},
    previewPlacement: () => {},
    preview: () => {},
    clearPreview: () => {},
    pointerPosition: (event) => event.position,
  };
  const row = () => ({
    session: draft.session,
    token: draft.token,
    x: draft.point?.[0] ?? '0',
    y: draft.point?.[1] ?? '0',
    vertices: structuredClone(draft.vertices),
    scene: draft.vertices.length >= 2 ? [{ target: { kind: 'polyline', id: draft.session } }] : [],
    rubber: null,
    snap: null,
    candidates: 0,
    chosen: null,
    can_add:
      !!draft.point &&
      !draft.vertices.some(
        (point, index) =>
          index === draft.vertices.length - 1 && String(point) === String(draft.point),
      ),
    can_finish: draft.vertices.length >= 2,
  });
  const respond = (request) => {
    if (request.type === 'begin_path') {
      draft = { session: `s${++session}`, token: '', point: null, vertices: [] };
      return { path: row() };
    }
    if (request.type === 'preview_path') {
      assert.equal(request.session, draft.session, 'request kept its original tool session');
      draft.token = `closed:${++serial}`;
      if (!/^-?\d+$/.test(request.placement.x)) {
        draft.point = null;
        throw new Error('Invalid X coordinate');
      }
      draft.point = [request.placement.x, request.placement.y];
      return { path: row() };
    }
    assert.equal(request.token, draft.token, 'accepted token passed unchanged');
    if (request.type === 'add_path_vertex') {
      assert.ok(row().can_add);
      draft.vertices.push(draft.point);
      draft.token = `closed:${++serial}`;
      return { path: row() };
    }
    if (request.type === 'back_path_vertex') {
      draft.vertices.pop();
      draft.token = `closed:${++serial}`;
      return { path: row() };
    }
    assert.equal(request.type, 'commit_path');
    assert.ok(row().can_finish);
    return {};
  };
  const transport = {
    inputId: () => String(serial + 1),
    errorText: (error) => error.message,
    send: async (request) => {
      requests.push(structuredClone(request));
      return override ? await override(request, respond) : respond(request);
    },
  };
  const imports = {
    './shared/tools/canvas-tool-panel': panel,
    './shared/controls/primitive-dimensions': { lineSnapControl: () => new Node('select'), polygonSidesControl: () => new Node('select') },
    './shared/controls/shape-repeat': { rememberShape() {} },
    './shared/drawing/alignment-guide': {paintLineAlignmentGuide() {} },
    './shared/controls/ui': ui,
    './shared/drawing/grid': { gridInput: () => ({}) },
    './shared/controls/dimensions': {
      dimension: (input, label) => input.setAttribute('aria-label', label),
      readDimension: (input) => input.value,
      writeDimension: (input, value) => {
        input.value = value;
      },
    },
    './shared/tools/preview-queue': queue,
    './shared/tools/two-point-tool': gesture,
    './shared/tools/path-keys': keys,
    './bridge/transport': transport,
  };
  const module = await compile(primitive ? 'primitive-tool' : 'path', imports);
  let tool;
  const apply = async () => {
      applied++;
    },
    status = (message) => statuses.push(message),
    changed = () => {},
    select = (target) => selected.push(target),
    cancel = () => {
      cancelled++;
      tool.clear();
    };
  tool = primitive
    ? new module.PrimitiveTool(shell, drawing, apply, changed, select, status, cancel, {capture: () => ({context}),resume: () => ({context})})
    : new module.PathTool(shell, drawing, apply, status, changed, select, cancel);
  const bar = primitive ? shell.placement : shell.placement.children[0],
    buttons = nodes(bar).filter((node) => node.tag === 'button');
  const button = (name) =>
    buttons.find((node) => node.attributes['aria-label'] === name || node.textContent === name);
  const x = nodes(bar).find((node) => node.attributes['aria-label']?.includes(' X ')),
    y = nodes(bar).find((node) => node.attributes['aria-label']?.includes(' Y '));
  const point = async (px, py, count) => {
    x.value = px;
    x.emit('input');
    y.value = py;
    y.emit('input');
    y.emit('keydown', { key: 'Enter', isComposing: false });
    await until(() => byClass(bar, 'path-count').textContent === `${count} points`);
  };
  const emit = (name, x, y, cx = 100, cy = 100) =>
    shell.svg.emit(name, {
      button: 0,
      pointerId: 1,
      clientX: cx,
      clientY: cy,
      position: { x: String(x), y: String(y), tolerance: 4 },
    });
  return {
    tool,
    shell,
    drawing,
    bar,
    x,
    y,
    button,
    point,
    emit,
    requests,
    statuses,
    selected,
    stage: () => byClass(bar, 'placement-stage').textContent,
    error: () => byClass(bar, 'placement-error'),
    session: () => draft?.session,
    override: (callback) => {
      override = callback;
    },
    counts: () => ({ applied, cancelled }),
    quiet: () => byClass(bar, 'placement-feedback').textContent !== 'Checking queued points…',
  };
}
test('path guidance follows accepted vertices, Back and Finish while preserving exact tokens and ordered points', async () => {
  const h = await setup();
  await h.tool.begin(context);
  assert.match(h.stage(), /Start/);
  assert.equal(h.button('Finish').disabled, true);
  const footer = byClass(h.bar, 'placement-footer');
  assert.ok(
    footer.children.includes(h.button('Finish')) && footer.children.includes(h.button('Cancel')),
  );
  await h.point('0', '0', 1);
  await until(h.quiet);
  assert.match(h.stage(), /next point/);
  await h.point('10000', '0', 2);
  await until(h.quiet);
  assert.match(h.stage(), /Continue or finish/);
  h.tool.key({ key: 'Backspace', preventDefault: () => {}, repeat: false });
  await until(() => byClass(h.bar, 'path-count').textContent === '1 points');
  await h.point('20000', '5000', 2);
  await until(h.quiet);
  h.tool.key({ key: 'Enter', preventDefault: () => {}, repeat: false });
  await until(() => h.counts().applied === 1 && h.selected.length === 1);
  assert.equal(h.requests.filter((row) => row.type === 'commit_path').length, 1);
  assert.equal(h.selected.length, 1);
  assert.equal(h.tool.active, false);
});
test('path invalid coordinates keep input/vertices and cannot finish using an earlier valid token', async () => {
  const h = await setup();
  await h.tool.begin(context);
  await h.point('0', '0', 1);
  await h.point('1000', '0', 2);
  await until(h.quiet);
  h.x.value = 'invalid';
  h.x.focus();
  h.x.emit('input');
  await until(() => !h.error().hidden && h.quiet());
  assert.equal(h.x.value, 'invalid');
  assert.equal(h.button('Finish').disabled, true);
  h.tool.key({ key: 'Enter', preventDefault: () => {} });
  await until(h.quiet);
  assert.equal(h.requests.filter((row) => row.type === 'commit_path').length, 0);
  assert.equal(byClass(h.bar, 'path-count').textContent, '2 points');
  const before = h.requests.length;
  h.y.emit('input', { isComposing: true });
  h.y.emit('keydown', { key: 'Enter', isComposing: true });
  h.y.emit('keydown', { key: 'Enter', repeat: true });
  assert.equal(h.requests.length, before);
  h.button('Cancel').emit('click');
  assert.equal(h.tool.active, false);
});
test('line and rectangle place continuously using the shared two-point gesture', async () => {
  for (const shape of ['line', 'rectangle']) {
    const h = await setup(true);
    await h.tool.begin(context, shape);
    assert.equal(h.bar.children.length, 0);
    h.emit('pointerdown', 0, 0);
    h.emit('pointerup', 0, 0);
    await until(() => h.requests.some((row) => row.type === 'add_path_vertex'));
    assert.equal(h.tool.active, true);
    h.emit('pointermove', 1000, 2000, 160, 140);
    h.emit('pointerdown', 1000, 2000, 160, 140);
    h.emit('pointerup', 1000, 2000, 160, 140);
    await until(() => h.counts().applied === 1 && h.selected.length === 1);
    assert.equal(h.requests.filter((row) => row.type === 'commit_path').length, 1);
    assert.equal(h.tool.active, true);
  }
});
test('replacing a shape suppresses late initialization errors and delayed start work cannot target the new session', async () => {
  const h = await setup(true);
  let rejectBegin;
  h.override((request, respond) =>
    request.type === 'begin_path'
      ? new Promise((_, reject) => {
          rejectBegin = reject;
        })
      : respond(request),
  );
  const old = h.tool.begin(context, 'line');
  await until(() => !!rejectBegin);
  h.override(null);
  await h.tool.begin(context, 'rectangle');
  rejectBegin(new Error('Old initialization error'));
  await old;
  assert.equal(h.tool.active, true);
  assert.equal(h.shell.svg.dataset.primitiveTool, 'rectangle');
  assert.ok(!h.statuses.includes('Old initialization error'));
  let finishStart;
  h.override((request, respond) => {
    if (request.type === 'preview_path' && request.placement.x === '0') {
      const reply = respond(request);
      return new Promise((resolve) => {
        finishStart = () => resolve(reply);
      });
    }
    return respond(request);
  });
  h.emit('pointerdown', 0, 0);
  h.emit('pointerup', 0, 0);
  await until(() => !!finishStart);
  h.emit('pointermove', 999, 100, 160, 140);
  await Promise.resolve();
  await Promise.resolve();
  h.tool.key({key:'Escape', preventDefault() {}});
  h.override(null);
  await h.tool.begin(context, 'rectangle');
  finishStart();
  for (let step = 0; step < 12; step++) await Promise.resolve();
  assert.ok(
    !h.requests.some(
      (row) =>
        row.type === 'preview_path' && row.session === h.session() && row.placement.x === '999',
    ),
  );
  assert.equal(h.tool.active, true);
  assert.equal(h.shell.svg.dataset.primitiveTool, 'rectangle');
  assert.ok(!h.statuses.includes('Old initialization error'));
});

test('a late completed shape cannot clear or select into a replacement tool', async () => {
  const h = await setup(true);
  await h.tool.begin(context, 'line');
  h.emit('pointerdown', 0, 0);
  h.emit('pointerup', 0, 0);
  await until(() => h.requests.some((row) => row.type === 'add_path_vertex'));
  let finishCommit;
  h.override((request, respond) => {
    if (request.type === 'commit_path') {
      const reply = respond(request);
      return new Promise((resolve) => {
        finishCommit = () => resolve(reply);
      });
    }
    return respond(request);
  });
  h.emit('pointerdown', 1000, 1000, 160, 140);
  h.emit('pointerup', 1000, 1000, 160, 140);
  await until(() => !!finishCommit);
  h.tool.clear();
  h.override(null);
  await h.tool.begin(context, 'rectangle');
  finishCommit();
  for (let turn = 0; turn < 12; turn++) await Promise.resolve();
  assert.equal(h.tool.active, true);
  assert.equal(h.shell.svg.dataset.primitiveTool, 'rectangle');
  assert.equal(h.counts().applied, 0);
  assert.deepEqual(h.selected, []);
  h.tool.key({key:'Escape', preventDefault() {}});
});

test('Exact position keeps native disclosure keys while Escape still reaches the active tool', async () => {
  const keys = [];
  let prevented = 0;
  const { DesktopInput } = await compile('workspace/desktop-input', { '../bridge/transport': {} });
  new DesktopInput({
    snapshot: () => ({}),
    controls: () => {},
    context: () => context,
    blocked: () => false,
    template: () => ({ gestureActive: false }),
    drawing: { cancelGesture: () => false, clearRouteSection: () => false },
    tools: () => ({
      key: (event) => {
        keys.push(event.key);
        event.preventDefault();
        return true;
      },
      releaseAlt: () => {},
    }),
    run: async () => {
      throw new Error('Native disclosure must not invoke a project action');
    },
    apply: async () => {},
  });
  const target = { matches: (selector) => selector === 'summary' };
  for (const key of ['Enter', ' ', 'Tab'])
    doc.emit('keydown', { target, key, preventDefault: () => prevented++ });
  assert.deepEqual(keys, []);
  assert.equal(prevented, 0);
  doc.emit('keydown', { target, key: 'Escape', preventDefault: () => prevented++ });
  assert.deepEqual(keys, ['Escape']);
  assert.equal(prevented, 1);
  const h = await setup();
  await h.tool.begin(context);
  const summary = nodes(h.bar).find((node) => node.tag === 'summary');
  summary.emit('keydown', { key: 'Enter', repeat: true, preventDefault: () => prevented++ });
  assert.equal(prevented, 2);
});
