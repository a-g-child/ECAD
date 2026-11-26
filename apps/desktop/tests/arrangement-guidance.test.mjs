/** Retained movement/layout controllers exercise exact proposals and shared panel controls. */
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
  classList = { toggle: () => {} };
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
    { exports, document, require: (name) => imports[name] },
  );
  return exports;
}
const panel = await compile('shared/tools/canvas-tool-panel', { '../controls/ui': ui });
async function until(condition) {
  for (let i = 0; i < 100; i++) {
    if (condition()) return;
    await Promise.resolve();
  }
  assert.fail('Tool did not settle');
}
function deferred() {
  let resolve, reject;
  const promise = new Promise((yes, no) => {
    resolve = yes;
    reject = no;
  });
  return { promise, resolve, reject };
}
const context = { revision: '7', view: 'v', selection: [{ kind: 'label', id: 'l' }] };
async function setup(layout = false) {
  const requests = [],
    statuses = [];
  let serial = 0,
    applied = 0,
    cleared = 0,
    override = null;
  const shell = {
    placement: new Node('div'),
    app: new Node('main'),
    canvas: new Node('div'),
    sheets: new Node('select'),
    inspector: new Node('aside'),
  };
  const drawing = {
    movement: null,
    preview: () => {},
    previewPlacement: () => {},
    clearPreview: () => {
      cleared++;
    },
  };
  const response = (request) => {
    if (request.x === 'invalid') throw new Error('Invalid exact coordinate');
    const row = {
      session: 'session',
      token: `closed:${++serial}`,
      x: request.x ?? '0',
      y: request.y ?? '0',
      valid: true,
      changed: true,
      scene: [],
      snap: null,
      candidates: 0,
      chosen: null,
    };
    return { [layout ? 'transform' : 'movement']: row };
  };
  const module = await compile(layout ? 'layout' : 'movement', {
    './shared/tools/canvas-tool-panel': panel,
    './shared/drawing/grid': { gridInput: () => ({}) },
    './shared/controls/ui': ui,
    './shared/controls/dimensions': {
      dimension: (node, name) => node.setAttribute('aria-label', name),
      readDimension: (node) => node.value,
      writeDimension: (node, value) => {
        node.value = value;
      },
    },
    './bridge/types': { keyOf: (target) => `${target.kind}:${target.id}` },
    './bridge/transport': {
      inputId: () => '1',
      errorText: (error) => error.message,
      send: async (request) => {
        requests.push(structuredClone(request));
        if (override) return override(request, response);
        if (request.type === 'action') return { request: 'move' };
        return response(request);
      },
    },
  });
  const Tool = layout ? module.LayoutTool : module.MovementTool;
  let tool;
  tool = new Tool(
    shell,
    drawing,
    async () => {
      applied++;
    },
    (text, error) => statuses.push({ text, error }),
    () => {},
    () => tool.clear(),
  );
  return {
    tool,
    shell,
    drawing,
    requests,
    statuses,
    response,
    get applied() {
      return applied;
    },
    get cleared() {
      return cleared;
    },
    override: (fn) => {
      override = fn;
    },
    stage: () => find(shell.placement, 'placement-stage').textContent,
    error: () => find(shell.placement, 'placement-error'),
  };
}
test('move guidance retains exact input, revokes old previews on errors and commits only the recovered token', async () => {
  const f = await setup();
  await f.tool.begin(context);
  assert.equal(f.stage(), '1 · Position selection');
  const footer = find(f.shell.placement, 'placement-footer');
  assert.ok(footer.children.includes(f.tool.applyButton));
  assert.ok(footer.children.includes(f.tool.cancelButton));
  f.tool.x.focus();
  f.tool.x.value = '9007199254740993';
  f.tool.x.emit('input');
  await until(() => !f.tool.pumping);
  assert.equal(f.tool.x.value, '9007199254740993');
  assert.equal(f.stage(), '2 · Review and apply');
  f.tool.x.value = 'invalid';
  f.tool.x.emit('input');
  await until(() => !f.tool.pumping);
  assert.equal(f.error().hidden, false);
  assert.equal(f.error().textContent, 'Invalid exact coordinate');
  assert.equal(f.tool.x.value, 'invalid');
  assert.equal(f.tool.applyButton.disabled, true);
  await f.tool.commit();
  assert.equal(f.requests.filter((r) => r.type === 'commit_move').length, 0);
  f.tool.x.value = '12345';
  f.tool.x.emit('input');
  await until(() => !f.tool.pumping);
  assert.equal(f.error().hidden, true);
  const token = f.tool.row.token;
  await f.tool.commit();
  assert.equal(f.requests.at(-1).token, token);
  assert.equal(f.applied, 1);
  assert.equal(f.tool.active, false);
});
test('movement and layout coordinates protect composition and repeated Enter while using final exact input', async () => {
  for (const layout of [false, true]) {
    const f = await setup(layout);
    await f.tool.begin(context, layout ? 'rotate' : 0);
    const before = f.requests.length;
    f.tool.x.value = '123';
    f.tool.x.emit('input', { isComposing: true });
    f.tool.x.emit('keydown', { key: 'Enter', isComposing: true });
    f.tool.x.emit('keydown', { key: 'Enter', repeat: true, preventDefault() {} });
    assert.equal(f.requests.length, before);
    f.tool.x.emit('compositionend');
    await until(() => !f.tool.pumping);
    assert.equal(f.requests.at(-1).x, '123');
    f.tool.x.emit('keydown', { key: 'Enter', preventDefault() {} });
    await until(() => f.applied === 1);
    assert.equal(f.requests.filter((r) => r.type.startsWith('commit_')).length, 1);
  }
});
test('layout distinguishes pivot, alignment and distribution, invalid replies and no-change reviews', async () => {
  const f = await setup(true);
  for (const kind of ['rotate', 'mirror', 'align', 'distribute']) {
    await f.tool.begin(context, kind);
    assert.equal(f.tool.coordinates.hidden, kind === 'distribute');
    assert.equal(f.tool.y.parentElement.hidden, kind === 'align' || kind === 'distribute');
    assert.equal(
      f.tool.coordinates.querySelector('summary').textContent,
      kind === 'align' || kind === 'distribute' ? 'Exact alignment coordinate' : 'Exact pivot',
    );
    assert.match(f.stage(), /Review/);
    f.tool.clear();
  }
  await f.tool.begin(context, 'align');
  f.override((r, respond) => {
    const reply = respond(r);
    reply.transform.changed = false;
    return reply;
  });
  f.tool.x.value = '0';
  f.tool.x.emit('input');
  await until(() => !f.tool.pumping);
  assert.equal(f.stage(), 'Layout already matches');
  assert.equal(f.tool.applyButton.disabled, false);
  f.override((r, respond) => {
    const reply = respond(r);
    reply.transform.valid = false;
    reply.message = 'Selected routes reject this layout';
    return reply;
  });
  f.tool.x.emit('input');
  await until(() => !f.tool.pumping);
  assert.equal(f.stage(), 'Check the layout');
  assert.equal(f.error().textContent, 'Selected routes reject this layout');
  assert.equal(f.tool.applyButton.disabled, true);
  f.override(null);
  f.tool.x.emit('input');
  await until(() => !f.tool.pumping);
  const token = f.tool.row.token;
  await f.tool.commit();
  assert.equal(f.requests.at(-1).token, token);
  assert.equal(f.applied, 1);
});
test('late preview failures cannot replace guidance after cancellation and a new tool session', async () => {
  for (const layout of [false, true]) {
    const f = await setup(layout);
    await f.tool.begin(context, layout ? 'rotate' : 0);
    const late = deferred();
    f.override((r, respond) => (r.type.startsWith('preview_') ? late.promise : respond(r)));
    f.tool.x.emit('input');
    f.tool.clear();
    await f.tool.begin(context, layout ? 'mirror' : 0);
    const stage = f.stage();
    late.reject(new Error('Old session error'));
    await until(() => !f.tool.pumping);
    assert.equal(f.stage(), stage);
    assert.equal(f.error().hidden, true);
    assert.equal(f.tool.active, true);
  }
});
test('drag release drains the latest move preview and stale pointer errors do not repeat announcements', async () => {
  const f = await setup();
  const handle = await f.tool.beginDrag(context, context.selection[0], {
    x: '0',
    y: '0',
    tolerance: 10,
  });
  assert.equal(f.tool.bar.hidden, true);
  const late = deferred();
  f.override((r, respond) =>
    r.type === 'preview_move' ? late.promise.then(() => respond(r)) : respond(r),
  );
  handle.point({ x: '1000', y: '2000', tolerance: 10 });
  const finished = handle.finish({ x: '3000', y: '4000', tolerance: 10 });
  assert.equal(f.requests.filter((r) => r.type === 'commit_move').length, 0);
  late.resolve();
  await finished;
  const previews = f.requests.filter((r) => r.type === 'preview_move');
  assert.equal(previews.at(-1).x, '3000');
  assert.equal(previews.at(-1).y, '4000');
  assert.equal(f.applied, 1);
  await f.tool.begin(context);
  assert.equal(f.tool.bar.hidden, false);
  f.override(() => {
    throw new Error('Invalid pointer placement');
  });
  f.drawing.movement.point('1', '2', 10);
  await until(() => !f.tool.pumping);
  f.drawing.movement.point('2', '3', 10);
  await until(() => !f.tool.pumping);
  assert.equal(f.statuses.filter((r) => r.text === 'Invalid pointer placement').length, 1);
  assert.equal(f.stage(), 'Check the position');
});

test('invalid drag releases cancel with no hidden active move, and precise entry remains explicit', async () => {
  const f = await setup();
  const handle = await f.tool.beginDrag(context, context.selection[0], {
    x: '0',
    y: '0',
    tolerance: 10,
  });
  f.override(() => {
    throw new Error('Destination is out of range');
  });
  await handle.finish({ x: '1', y: '2', tolerance: 10 });
  assert.equal(f.applied, 0);
  assert.equal(f.tool.active, false);
  assert.equal(f.statuses.at(-1).text, 'Destination is out of range');
  f.override(null);
  await f.tool.begin(context);
  assert.equal(f.tool.bar.hidden, false);
  assert.equal(f.tool.dragging, false);
});
