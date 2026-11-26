/** Real retained wire/route controllers exercise staged intent and exact proposal ownership. */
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
  style = {};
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
const { PreviewQueue } = await compile('shared/tools/preview-queue');
const keys = await compile('shared/tools/path-keys');
const wirePanel = await compile('editors/sheet/wire-tool-panel', {
  '../../shared/tools/canvas-tool-panel': panel,
  '../../shared/controls/ui': ui,
});
const context = { revision: '7', view: 'v', selection: [] };
async function setup(route = false) {
  let serial = 0,
    lifetime = 0,
    vertex = null,
    override = null,
    applied = 0,
    cleared = 0;
  const requests = [],
    statuses = [];
  const shell = {
    placement: new Node('div'),
    svg: new Node('svg'),
    canvas: new Node('div'),
    inspector: new Node('aside'),
    sheets: new Node('select'),
  };
  const drawing = {
    preview: () => {},
    clearPreview: () => {
      cleared++;
    },
  };
  const respond = (r) => {
    const q = r.request;
    if (q.operation === 'commit') return {};
    if (q.operation === 'begin') {
      lifetime++;
      vertex = q.vertex ?? null;
    }
    if (q.operation === 'choose') vertex = q.vertex ? q.index : null;
    const p = q.placement;
    if (route) {
      if (p?.value === 'invalid' || p?.point?.includes('invalid'))
        throw new Error('Invalid route coordinate');
      return {
        route_segment: {
          session: `s${lifetime}`,
          token: `closed:${++serial}`,
          vertex,
          segment: 0,
          segments: 3,
          horizontal: true,
          coordinate: p?.value ?? '0',
          position: p?.point ?? ['0', '0'],
          scene: [],
        },
      };
    }
    const dest = p?.destination;
    return {
      wire: {
        session: `s${lifetime}`,
        token: `closed:${++serial}`,
        scene: [],
        cursor: [p?.cursor.x ?? '0', p?.cursor.y ?? '0'],
        connector:
          dest && dest !== p.source
            ? { target: { kind: 'anchor', id: dest }, position: ['0', '0'], label: dest }
            : null,
        valid: !!p?.source && !!dest && dest !== p.source,
        message: 'Connection guidance from Rust',
        route_choices: [{ id: 'c', label: 'Conductor C', reason: null }],
        route_existing: q.route_existing ?? false,
        selected_conductor: q.operation === 'choose' ? q.conductor : null,
        existing_route: null,
        matches: [],
      },
    };
  };
  const module = await compile(
    route ? 'editors/sheet/route-segment-tool' : 'editors/sheet/wire-tool',
    {
      './wire-tool-panel': wirePanel,
      '../../shared/tools/canvas-tool-panel': panel,
      '../../shared/tools/preview-queue': { PreviewQueue },
      '../../shared/tools/path-keys': keys,
      '../../shared/tools/connector-highlight': {
        ConnectorHighlight: class {
          clear() {}
          render() {}
        },
        connectorToleranceUm: () => 10,
      },
      '../../shared/drawing/grid': { gridInput: () => ({}) },
      '../../shared/controls/ui': ui,
      '../../shared/controls/dimensions': {
        dimension: (n, label) => n.setAttribute('aria-label', label),
        readDimension: (n) => n.value,
        writeDimension: (n, value) => {
          n.value = value;
        },
      },
      '../../bridge/transport': {
        errorText: (e) => e.message,
        inputId: () => '1',
        send: async (r) => {
          requests.push(structuredClone(r));
          return override ? override(r, respond) : respond(r);
        },
      },
    },
  );
  let tool;
  const owner = {
    shell,
    drawing,
    apply: async () => {
      applied++;
    },
    controls: () => {},
    status: (text, error) => statuses.push({ text, error }),
    cancel: () => tool.clear(),
  };
  tool = route ? new module.RouteSegmentTool(owner) : new module.WireTool(owner);
  return {
    tool,
    shell,
    drawing,
    requests,
    statuses,
    respond,
    override: (fn) => {
      override = fn;
    },
    get applied() {
      return applied;
    },
    get cleared() {
      return cleared;
    },
    stage: () => find(shell.placement, 'placement-stage').textContent,
    error: () => find(shell.placement, 'placement-error'),
  };
}
async function click(f, anchor, x = '0', y = '0') {
  f.tool.enqueue(() => f.tool.click({ anchor, point: { x, y, tolerance: 10 }, suppressed: false }));
  await f.tool.intents;
}
test('wire stages follow accepted source and bends, and ambiguity requires an explicit connection choice', async () => {
  const f = await setup();
  await f.tool.begin(context);
  assert.match(f.stage(), /Choose start position/);
  await click(f, null);
  assert.equal(f.error().hidden, true);
  assert.deepEqual(Array.from(f.tool.origin), ['0', '0']);
  f.tool.clear();
  await f.tool.begin(context);
  await click(f, 'a');
  assert.equal(f.error().hidden, true);
  await click(f, null, '10000', '20000');
  assert.equal(f.tool.points.length, 1);
  assert.match(find(f.shell.placement, 'placement-instruction').textContent, /1 accepted bends/);
  f.tool.key({ key: 'Backspace', preventDefault() {} });
  await f.tool.intents;
  assert.equal(f.tool.points.length, 0);
  f.override((r, respond) => {
    const reply = respond(r);
    if (reply.wire && r.request.placement?.source && r.request.placement?.destination === 'b') {
      reply.wire.matches = [{ id: 'existing', label: 'Existing conductor', route: 'r' }];
      reply.wire.valid = r.request.placement.choice === 'existing';
    }
    return reply;
  });
  await click(f, 'b');
  assert.match(f.stage(), /Choose connection/);
  assert.equal(f.error().hidden, true);
  assert.equal(f.tool.finishButton.disabled, true);
  assert.match(f.tool.finishButton.title, /Choose an existing/);
  f.tool.choices.value = 'existing';
  f.tool.choices.emit('change');
  await f.tool.previews.drain();
  assert.equal(f.stage(), 'Review connection');
  assert.equal(f.tool.finishButton.disabled, false);
  const token = f.tool.row.token;
  f.tool.finishButton.emit('click');
  await f.tool.intents;
  assert.equal(f.requests.at(-1).request.token, token);
  assert.equal(f.applied, 1);
});
test('free-end drag release retains click routing and completion revokes its late handle', async () => {
  const f = await setup();
  f.override((request, respond) => {
    const reply = respond(request);
    if (reply.wire) {
      reply.wire.origin = ['10000', '20000'];
      reply.wire.continuing = true;
      reply.wire.valid = request.request.operation === 'preview';
    }
    return reply;
  });
  const handle = await f.tool.beginContinuation(context, { id: 'route' }, 'B', {
    x: '10000',
    y: '20000',
    tolerance: 10,
  });
  assert.equal(f.requests.at(-1).request.operation, 'continue');
  assert.equal(f.requests.at(-1).request.end, 'B');
  handle.point({ x: '30000', y: '20000', tolerance: 10 });
  await handle.finish({ x: '30000', y: '20000', tolerance: 10 });
  assert.equal(f.tool.active, true);
  assert.equal(f.applied, 0);
  assert.equal(f.tool.points.length, 1);
  await click(f, null, '40000', '30000');
  assert.equal(f.tool.points.length, 2);
  f.shell.svg.emit('dblclick', { button: 0, preventDefault() {}, stopImmediatePropagation() {} });
  await f.tool.intents;
  assert.equal(f.applied, 1);
  assert.equal(f.tool.active, false);
  handle.point({ x: '50000', y: '30000', tolerance: 10 });
  await handle.finish({ x: '50000', y: '30000', tolerance: 10 });
  assert.equal(f.applied, 1);
});
test('wire targets commit on an accepted click, never from hover or Finish alone', async () => {
  for (const kind of ['free_end', 'section']) {
    const f = await setup();
    await f.tool.begin(context);
    await click(f, 'a');
    f.override((request, respond) => {
      const reply = respond(request);
      if (reply.wire && request.request.operation === 'preview') {
        reply.wire.connector = {
          kind,
          target: { kind: 'route', id: 'other' },
          position: ['30000', '0'],
          available: true,
          end: 'A',
          segment: 0,
          label: 'Join target',
        };
        reply.wire.valid = !!request.request.placement.join;
        reply.wire.join_notices = ['Keep numbering on the retained wire.'];
      }
      return reply;
    });
    f.tool.cursor = {
      anchor: null,
      point: { x: '30000', y: '0', tolerance: 10 },
      suppressed: false,
    };
    f.tool.queue();
    await f.tool.previews.drain();
    assert.equal(f.tool.finishButton.disabled, true);
    f.tool.key({ key: 'Enter', preventDefault() {} });
    await f.tool.intents;
    assert.equal(f.applied, 0);
    await click(f, null, '30000', '0');
    const accepted = f.requests.filter((r) => r.request.operation === 'preview').at(-1);
    assert.equal(accepted.request.placement.join.kind, kind);
    assert.equal(f.requests.at(-1).request.operation, 'commit');
    assert.match(f.statuses.at(-1).text, /Keep numbering/);
    assert.equal(f.applied, 1);
  }
});
test('a late hover cannot retarget a join while its accepted click is draining', async () => {
  const f = await setup();
  await f.tool.begin(context);
  await click(f, 'a');
  const started = deferred(),
    gate = deferred();
  let held = false;
  f.override(async (request, respond) => {
    const reply = respond(request);
    if (reply.wire && request.request.operation === 'preview') {
      reply.wire.connector = {
        kind: 'free_end',
        target: { kind: 'route', id: 'other' },
        position: ['30000', '0'],
        end: 'A',
        available: true,
        label: 'Join end',
      };
      reply.wire.valid = !!request.request.placement.join;
      if (!held) {
        held = true;
        started.resolve();
        await gate.promise;
      }
    }
    return reply;
  });
  const accepted = click(f, null, '30000', '0');
  await started.promise;
  f.tool.hover = { anchor: 'b', point: { x: '0', y: '0', tolerance: 10 }, suppressed: false };
  gate.resolve();
  await accepted;
  await f.tool.previews.drain();
  const acceptedPreview = f.requests.filter((r) => r.request.operation === 'preview').at(-1);
  assert.equal(acceptedPreview.request.placement.join.route, 'other');
  assert.equal(acceptedPreview.request.placement.cursor.x, '30000');
  assert.equal(f.requests.at(-1).request.operation, 'commit');
  assert.equal(f.applied, 1);
});
test('conductor-first routing selects a real conductor before pins and retains its no-edit existing-route behavior', async () => {
  const f = await setup();
  await f.tool.begin(context, true);
  assert.match(f.stage(), /Choose conductor/);
  const footer = find(f.shell.placement, 'placement-footer');
  assert.ok(footer.children.includes(f.tool.cancelButton));
  f.tool.conductors.value = 'c';
  f.tool.conductors.emit('change');
  await f.tool.intents;
  assert.match(f.stage(), /Choose source pin/);
  f.tool.clear();
  await f.tool.begin(context, true);
  f.override((r, respond) => {
    const reply = respond(r);
    if (r.request.operation === 'choose') {
      reply.wire.existing_route = 'r';
      reply.wire.valid = true;
    }
    return reply;
  });
  f.tool.conductors.value = 'c';
  f.tool.conductors.emit('change');
  await f.tool.intents;
  assert.equal(f.applied, 1);
  assert.equal(f.tool.active, false);
  assert.match(f.statuses.at(-1).text, /drawing unchanged/);
});
test('wire cancellation suppresses old preview and initialization errors, and stale Finish cannot clear a replacement', async () => {
  const f = await setup();
  await f.tool.begin(context);
  const late = deferred();
  f.override((r, respond) => (r.request.operation === 'preview' ? late.promise : respond(r)));
  f.tool.enqueue(() =>
    f.tool.click({ anchor: 'a', point: { x: '0', y: '0', tolerance: 10 }, suppressed: false }),
  );
  await until(() => f.requests.some((r) => r.request.operation === 'preview'));
  f.tool.clear();
  await f.tool.begin(context);
  late.reject(new Error('Old preview failed'));
  await f.tool.intents;
  assert.equal(f.error().hidden, true);
  assert.equal(f.tool.pending, 0);
  const begin = deferred();
  f.override((r, respond) => (r.request.operation === 'begin' ? begin.promise : respond(r)));
  const old = f.tool.begin(context);
  f.tool.clear();
  f.override(null);
  await f.tool.begin(context);
  begin.reject(new Error('Old initialization failed'));
  await old;
  assert.equal(f.tool.active, true);
  assert.equal(f.error().hidden, true);
  await click(f, 'a');
  const commit = deferred();
  f.override((r, respond) => (r.request.operation === 'commit' ? commit.promise : respond(r)));
  const finished = click(f, 'b');
  await until(() => f.requests.some((r) => r.request.operation === 'commit'));
  const count = f.requests.length,
    pending = f.tool.pending;
  f.tool.suppressed = true;
  f.tool.releaseAlt();
  f.tool.key({ key: 'Backspace', preventDefault() {} });
  assert.equal(f.requests.length, count);
  assert.equal(f.tool.pending, pending);
  f.tool.clear();
  await f.tool.begin(context);
  commit.resolve({});
  await finished;
  assert.equal(f.tool.active, true);
  assert.equal(f.applied, 0);
});
test('route geometry keeps exact values and local errors, protects composition/repeats and revokes old tokens', async () => {
  const f = await setup(true);
  await f.tool.begin(context);
  assert.equal(f.stage(), 'Review segment');
  assert.equal(f.tool.axis.textContent, 'Y');
  assert.equal(f.tool.y.parentElement.hidden, true);
  const before = f.requests.length;
  f.tool.coordinate.value = 'invalid';
  f.tool.coordinate.emit('input', { isComposing: true });
  f.tool.coordinate.emit('keydown', { key: 'Enter', isComposing: true });
  assert.equal(f.requests.length, before);
  f.tool.coordinate.emit('compositionend');
  await f.tool.previews.drain();
  assert.equal(f.error().textContent, 'Invalid route coordinate');
  assert.equal(f.tool.coordinate.value, 'invalid');
  await f.tool.commit();
  assert.equal(f.applied, 0);
  f.tool.coordinate.focus();
  f.tool.coordinate.value = '9007199254740993';
  f.tool.coordinate.emit('input');
  await f.tool.previews.drain();
  assert.equal(f.tool.coordinate.value, '9007199254740993');
  assert.equal(f.error().hidden, true);
  assert.equal(f.statuses.at(-1).error, false);
  f.tool.coordinate.emit('keydown', { key: 'Enter', repeat: true, preventDefault() {} });
  assert.equal(f.applied, 0);
  const token = f.tool.row.token;
  await f.tool.commit();
  assert.equal(f.requests.at(-1).request.token, token);
  assert.equal(f.applied, 1);
});
test('route part changes lock stale Apply, switch vertex fields and retain local validation failures', async () => {
  const f = await setup(true);
  await f.tool.begin(context);
  const held = deferred();
  f.override((r, respond) =>
    r.request.operation === 'choose' ? held.promise.then(() => respond(r)) : respond(r),
  );
  f.tool.segment.value = 'v:1';
  f.tool.segment.emit('change');
  assert.equal(f.tool.applyButton.disabled, true);
  await f.tool.commit();
  assert.equal(f.applied, 0);
  held.resolve();
  await until(() => !f.tool.choosing);
  assert.equal(f.stage(), 'Review interior vertex');
  assert.equal(f.tool.axis.textContent, 'X');
  assert.equal(f.tool.y.parentElement.hidden, false);
  f.override(() => {
    throw new Error('Part choice rejected');
  });
  f.tool.segment.value = '0';
  f.tool.segment.emit('change');
  await until(() => !f.tool.choosing);
  assert.equal(f.error().textContent, 'Part choice rejected');
  assert.equal(f.tool.applyButton.disabled, true);
  assert.ok(f.cleared > 0);
});
test('route drag release drains final exact pointer intent and obsolete initialization cannot create a new handle', async () => {
  const f = await setup(true);
  const handle = await f.tool.beginDrag(context, { x: '0', y: '0', tolerance: 10, routeVertex: 1 });
  assert.equal(f.tool.bar.hidden, true);
  const held = deferred();
  f.override((r, respond) =>
    r.request.operation === 'preview' ? held.promise.then(() => respond(r)) : respond(r),
  );
  handle.point({ x: '1000', y: '2000', tolerance: 10 });
  const finished = handle.finish({ x: '3000', y: '4000', tolerance: 10 });
  assert.equal(f.applied, 0);
  held.resolve();
  await finished;
  assert.deepEqual(
    f.requests.filter((r) => r.request.operation === 'preview').at(-1).request.placement.point,
    ['3000', '4000'],
  );
  assert.equal(f.applied, 1);
  const begin = deferred();
  f.override((r, respond) => (r.request.operation === 'begin' ? begin.promise : respond(r)));
  const stale = f.tool.beginDrag(context, { x: '0', y: '0', tolerance: 10 });
  f.tool.clear();
  f.override(null);
  await f.tool.begin(context);
  begin.resolve(f.respond({ request: { operation: 'begin' } }));
  assert.equal(await stale, null);
  assert.equal(f.tool.active, true);
});

test('section collapse applies one closed proposal directly and Delete leaves text editing intact', async () => {
  const f = await setup(true);
  await f.tool.begin(context);
  const count = f.requests.length;
  f.tool.key({
    key: 'Delete',
    target: f.tool.coordinate,
    preventDefault() {
      assert.fail('text Delete consumed');
    },
  });
  assert.equal(f.requests.length, count);
  f.tool.key({ key: 'Delete', target: f.shell.canvas, repeat: true, preventDefault() {} });
  assert.equal(f.requests.length, count);
  f.tool.key({ key: 'Delete', target: f.shell.canvas, preventDefault() {} });
  assert.equal(f.requests.length, count);
  f.tool.removeButton.emit('click');
  await f.tool.previews.drain();
  await until(() => f.applied === 1);
  const proposed = f.requests.filter((r) => r.request.operation === 'preview').at(-1);
  assert.equal(proposed.request.placement.kind, 'remove');
  assert.equal(f.requests.at(-1).request.operation, 'commit');
  assert.equal(f.applied, 1);
});

async function cutSetup() {
  const shell = {
    placement: new Node('div'),
    canvas: new Node('div'),
    sheets: new Node('select'),
    inspector: new Node('aside'),
  };
  let tool,
    applied = 0,
    respond = async () => ({});
  const requests = [],
    previews = [];
  const module = await compile('editors/sheet/route-cut-tool', {
    '../../shared/tools/canvas-tool-panel': panel,
    '../../shared/controls/ui': ui,
    '../../bridge/transport': {
      inputId: () => '1',
      errorText: (error) => error.message,
      send: async (request) => {
        requests.push(request);
        return respond(request);
      },
    },
  });
  tool = new module.RouteCutTool({
    shell,
    drawing: { clearPreview() {}, previewReplacement: (...args) => previews.push(args) },
    controls() {},
    status() {},
    cancel: () => tool.clear(),
    apply: async () => {
      applied++;
    },
  });
  const row = {
    token: 'closed-cut',
    index: 2,
    removed: [{ kind: 'route', id: 'old' }],
    pieces: [],
    notices: ['Keep one piece in cable C1; assign the other separately.'],
  };
  return {
    tool,
    row,
    requests,
    previews,
    applied: () => applied,
    respond: (fn) => {
      respond = fn;
    },
  };
}
test('electrical Delete applies the captured cut once without a confirmation or checkbox', async () => {
  const f = await cutSetup();
  await f.tool.begin(f.row);
  assert.equal(f.requests.length, 1);
  assert.equal(f.requests[0].type, 'commit_route_cut');
  assert.equal(f.requests[0].token, 'closed-cut');
  assert.equal(f.requests[0].acknowledged, true);
  assert.equal(f.applied(), 1);
  assert.equal(f.tool.active, false);
});
test('obsolete cut replies cannot close a replacement; failed cuts expose retry and cancel', async () => {
  const f = await cutSetup();
  const held = deferred(),
    replacement = deferred();
  f.respond(() => held.promise);
  const committing = f.tool.begin(f.row);
  f.tool.clear();
  f.respond(() => replacement.promise);
  const next = f.tool.begin({ ...f.row, token: 'replacement', notices: [] });
  held.resolve({});
  await committing;
  assert.equal(f.tool.active, true);
  assert.equal(f.tool.row.token, 'replacement');
  assert.equal(f.applied(), 0);
  replacement.reject(new Error('Project changed'));
  await next;
  assert.equal(f.tool.active, true);
  assert.equal(f.tool.error, 'Project changed');
  assert.equal(f.tool.bar.hidden, false);
  f.tool.key({ key: 'Escape', preventDefault() {} });
  assert.equal(f.tool.active, false);
});
