/** Retained placement controls, preview races and visible guidance without native services. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import vm from 'node:vm';
import ts from 'typescript';
const doc = { activeElement: null };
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
  classList = { toggle: () => {} };
  constructor(tag, text = '') {
    this.tag = tag;
    this.textContent = text;
  }
  set textContent(text) {
    this.content = text;
    this.writes++;
  }
  get textContent() {
    return this.content;
  }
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
  emit(name, event = {}) {
    for (const callback of this.listeners[name] ?? []) callback({ target: this, ...event });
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
}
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
    {
      exports,
      document: doc,
      require: (name) => imports[name],
    },
  );
  return exports;
};
const { PreviewQueue } = await compile('shared/tools/preview-queue');
const sharedPanel = await compile('shared/tools/canvas-tool-panel', { '../controls/ui': ui });
const panel = await compile('shared/tools/placement-panel', {
  './canvas-tool-panel': sharedPanel,
  '../controls/ui': ui,
});
const text = await compile('text', { './shared/controls/ui': ui });
const content = await compile('shared/text/text-content', {
  '../../text': text,
  '../controls/ui': ui,
  '../controls/control-help': { controlHelp: () => {} },
  './template-text-codec': {},
  './template-variable-picker': {},
});
const nodes = (root) => [root, ...root.children.flatMap(nodes)];
const byClass = (root, name) =>
  nodes(root).find((node) => node.className.split(' ').includes(name));
async function until(condition) {
  for (let turn = 0; turn < 100; turn++) {
    if (condition()) return;
    await Promise.resolve();
  }
  assert.fail('Guidance did not reach the expected state');
}
async function setup(kind = 'annotation', repeat = false) {
  let serial = 0,
    session = 0,
    previewOverride = null;
  const requests = [],
    selected = [],
    statuses = [];
  let applied = 0,
    cancelled = 0;
  const shell = {
    placement: new Node('section'),
    app: new Node('main'),
    canvas: new Node('div'),
    sheets: new Node('select'),
    inspector: new Node('aside'),
  };
  const drawing = { movement: null, previewPlacement: () => {}, clearPreview: () => {} };
  const row = (request, valid) => ({
    session: `s${session}`,
    token: valid ? `closed:${++serial}` : '',
    x: request?.placement?.x ?? '0',
    y: request?.placement?.y ?? '0',
    text: request?.placement?.text ?? '',
    scene: valid
      ? [
          {
            target: {
              kind: kind === 'symbol' ? 'symbol' : 'label',
              id: repeat ? `fresh${session}` : 'fresh',
            },
          },
        ]
      : [],
    snap: null,
    candidates: 0,
    chosen: null,
    valid,
  });
  const respond = (request) => {
    const placement = request.placement;
    if (!placement.text.trim()) throw new Error('Enter nonblank annotation text');
    if (!/^-?\d+$/.test(placement.x)) throw new Error('Invalid X coordinate');
    return { [kind === 'symbol' ? 'symbol_placement' : 'annotation']: row(request, true) };
  };
  const { PlacementTool } = await compile('shared/tools/placement-tool', {
    './placement-panel': panel,
    './preview-queue': { PreviewQueue },
    '../drawing/grid': { gridInput: () => ({}) },
    '../controls/dimensions': {
      dimension: (input, label) => input.setAttribute('aria-label', label),
      readDimension: (input) => input.value,
      writeDimension: (input, value) => {
        input.value = value;
      },
    },
    '../controls/ui': ui,
    '../../text': text,
    '../text/text-content': content,
    '../../bridge/transport': {
      inputId: () => String(serial + 1),
      errorText: (error) => error.message,
      send: async (request) => {
        requests.push(structuredClone(request));
        if (request.type.startsWith('begin_')) {
          session++;
          return { [kind === 'symbol' ? 'symbol_placement' : 'annotation']: row(null, false) };
        }
        if (request.type.startsWith('preview_'))
          return previewOverride ? await previewOverride(request, respond) : respond(request);
        return {};
      },
    },
  });
  const tool = new PlacementTool(
    shell,
    drawing,
    async () => {
      applied++;
    },
    (message) => statuses.push(message),
    () => {},
    (target) => selected.push(target),
    () => {
      cancelled++;
      tool.clear();
    },
    kind === 'symbol'
      ? {
          kind: 'symbol',
          name: 'Symbol',
          field: 'Device designation',
          action: 'drawing.device.place',
        }
      : undefined,
    repeat
      ? {
          capture: () => ({ project: 'p', context }),
          resume: () => ({
            context: { ...context, revision: { epoch: 'e', sequence: String(applied + 1) } },
            snapshot: {},
          }),
          symbol: (initial, text, position) => ({ ...initial, text: '-X2', position }),
        }
      : undefined,
  );
  const bar = shell.placement.children[0];
  const input = nodes(bar).find((node) => node.className.includes('placement-text'));
  const x = nodes(bar).find((node) => node.attributes['aria-label']?.includes(' X '));
  const apply = nodes(bar).find((node) => node.tag === 'button' && node.textContent === 'Apply');
  const cancel = nodes(bar).find((node) => node.tag === 'button' && node.textContent === 'Cancel');
  const field = (value) => {
    input.value = value;
    input.emit('input');
  };
  return {
    tool,
    shell,
    drawing,
    bar,
    input,
    x,
    apply,
    cancel,
    field,
    requests,
    selected,
    statuses,
    stage: () => byClass(bar, 'placement-stage').textContent,
    error: () => byClass(bar, 'placement-error'),
    preview: (callback) => {
      previewOverride = callback;
    },
    counts: () => ({ applied, cancelled }),
  };
}
const context = {
  revision: { epoch: 'e', sequence: '1' },
  selection: [],
  view: 'v',
  sheet: 'sheet',
  focus: 'canvas',
};
test('text placement exposes content/position stages and keeps the actual actions outside the scrollable body', async () => {
  const h = await setup();
  await h.tool.begin(context);
  assert.match(h.stage(), /Enter text/);
  assert.equal(h.apply.disabled, true);
  assert.equal(h.cancel.disabled, false);
  assert.equal(doc.activeElement, h.input);
  const footer = byClass(h.bar, 'placement-footer'),
    body = byClass(h.bar, 'placement-body');
  assert.ok(footer.children.includes(h.apply) && footer.children.includes(h.cancel));
  assert.ok(!nodes(body).includes(h.apply));
  const details = byClass(h.bar, 'placement-coordinates');
  assert.equal(details.open, true);
  details.open = false;
  h.field('Literal Ω <text>\nNext line');
  await until(() => !h.apply.disabled);
  assert.match(h.stage(), /Position and place/);
  assert.equal(details.open, false);
  const stageWrites = byClass(h.bar, 'placement-stage').writes;
  const instructionWrites = byClass(h.bar, 'placement-instruction').writes;
  const reports = h.statuses.length;
  h.drawing.movement.point('4', '5', 0);
  await until(() => !h.apply.disabled);
  assert.equal(byClass(h.bar, 'placement-stage').writes, stageWrites);
  assert.equal(byClass(h.bar, 'placement-instruction').writes, instructionWrites);
  assert.equal(h.statuses.length, reports);
  let prevented = false;
  h.input.emit('keydown', {
    key: 'Enter',
    preventDefault: () => {
      prevented = true;
    },
  });
  assert.equal(prevented, false);
  assert.equal(h.requests.filter((row) => row.type.startsWith('commit')).length, 0);
  assert.match(h.input.attributes['aria-describedby'], /placement-help-/);
});
test('invalid previews retain exact input, show local errors and cannot reuse the previous valid token', async () => {
  const h = await setup();
  await h.tool.begin(context);
  h.field('Keep this text');
  await until(() => !h.apply.disabled);
  h.x.value = 'not a coordinate';
  h.x.focus();
  h.x.emit('input');
  await until(() => !h.error().hidden);
  assert.equal(h.error().textContent, 'Invalid X coordinate');
  assert.equal(h.x.value, 'not a coordinate');
  assert.equal(h.input.value, 'Keep this text');
  await h.tool.commit();
  assert.equal(h.requests.filter((row) => row.type.startsWith('commit')).length, 0);
  assert.equal(h.apply.disabled, true);
  assert.equal(h.cancel.disabled, false);
  h.x.value = '12345';
  h.x.emit('input');
  await until(() => !h.apply.disabled);
  assert.equal(h.error().hidden, true);
  await h.tool.commit();
  const preview = h.requests.filter((row) => row.type.startsWith('preview')).at(-1);
  assert.equal(preview.placement.x, '12345');
  assert.equal(h.requests.at(-1).type, 'commit_annotation');
  assert.equal(h.counts().applied, 1);
  assert.equal(h.tool.active, false);
});
test('latest preview wins, stale errors stay hidden and Apply waits for the final closed proposal', async () => {
  const h = await setup();
  await h.tool.begin(context);
  let rejectOld;
  h.preview(async (request, respond) =>
    request.placement.text === 'old'
      ? await new Promise((_, reject) => {
          rejectOld = reject;
        })
      : respond(request),
  );
  h.field('old');
  await until(() => !!rejectOld);
  h.field('new');
  assert.equal(h.apply.disabled, true);
  const committing = h.tool.commit();
  rejectOld(new Error('Old error must not appear'));
  await committing;
  assert.equal(h.requests.filter((row) => row.type === 'commit_annotation').length, 1);
  assert.equal(h.requests.find((row) => row.type === 'commit_annotation').token, 'closed:1');
  assert.ok(!h.statuses.includes('Old error must not appear'));
  assert.equal(h.counts().applied, 1);
});
test('repeated pointer errors do not re-announce the same local error and cancellation ignores late replies', async () => {
  const h = await setup();
  await h.tool.begin(context);
  h.field('   ');
  await until(() => !h.error().hidden);
  const writes = h.error().writes;
  h.drawing.movement.point('1', '2', 10);
  await until(() => h.requests.filter((row) => row.type === 'preview_annotation').length === 2);
  await until(
    () =>
      h.stage() === 'Check the fields' && byClass(h.bar, 'placement-feedback').textContent === '',
  );
  assert.equal(h.error().writes, writes);
  assert.equal(
    h.statuses.filter((message) => message === 'Enter nonblank annotation text').length,
    1,
  );
  assert.equal(h.input.value, '   ');
  let finish;
  h.preview(
    async (request, respond) =>
      await new Promise((resolve) => {
        finish = () => resolve(respond(request));
      }),
  );
  h.field('Pending');
  await until(() => !!finish);
  h.cancel.emit('click');
  finish();
  await until(() => !h.tool.active);
  await Promise.resolve();
  assert.equal(h.counts().cancelled, 1);
  assert.equal(h.error().hidden, true);
  assert.equal(h.counts().applied, 0);
});
test('symbol placement offers three compact fields and keeps existing-device designation read-only', async () => {
  const h = await setup('symbol');
  await h.tool.begin(context, { text: '-M1', device: 'device', position: ['100', '200'] });
  await until(() => !h.apply.disabled);
  assert.equal(h.input.readOnly, true);
  assert.equal(nodes(h.bar).filter((node) => node.tag === 'input').length, 3);
  h.input.emit('keydown', {
    key: 'Enter',
    ctrlKey: true,
    isComposing: true,
    preventDefault: () => {},
  });
  assert.equal(h.requests.filter((row) => row.type === 'commit_symbol').length, 0);
  await h.tool.commit();
  assert.equal(h.requests.at(-1).type, 'commit_symbol');
  assert.equal(h.counts().applied, 1);
});

test('Place another commits the closed text proposal then rearms a new session; Apply still finishes once', async () => {
  const h = await setup('annotation', true);
  await h.tool.begin(context);
  h.field('Repeated text');
  await until(() => !h.apply.disabled);
  await h.tool.commit(true);
  await until(() => !h.apply.disabled);
  assert.equal(h.tool.active, true);
  assert.equal(h.input.value, 'Repeated text');
  assert.equal(h.counts().applied, 1);
  assert.equal(h.requests.filter((r) => r.type === 'begin_annotation').length, 2);
  await h.tool.commit();
  assert.equal(h.tool.active, false);
  assert.equal(h.counts().applied, 2);
  assert.notEqual(h.selected[0].id, h.selected[1].id);
  const commits = h.requests.filter((r) => r.type === 'commit_annotation');
  assert.notEqual(commits[0].token, commits[1].token);
});
test('symbol continuation retains bindings for the fresh proposal and Escape cancels only the next placement', async () => {
  const h = await setup('symbol', true),
    mapping = [{ pin: 'p', number: '001', terminal: null }];
  await h.tool.begin(context, { text: '-X1', position: ['0', '0'], symbol: 'source', mapping });
  await until(() => !h.apply.disabled);
  await h.tool.commit(true);
  await until(() => !h.apply.disabled);
  assert.equal(h.input.value, '-X2');
  const starts = h.requests.filter((r) => r.type === 'begin_symbol');
  assert.deepEqual(starts[1].mapping, mapping);
  assert.equal(starts[1].context.revision.sequence, '2');
  h.tool.key({ key: 'Escape', preventDefault() {} });
  assert.equal(h.tool.active, false);
  assert.equal(h.counts().applied, 1);
  assert.equal(h.counts().cancelled, 1);
});
test('composition and repeated Enter cannot commit or start another occurrence', async () => {
  const h = await setup('annotation', true);
  await h.tool.begin(context);
  h.field('Text');
  await until(() => !h.apply.disabled);
  let prevented = false;
  h.input.emit('keydown', {
    key: 'Enter',
    repeat: true,
    preventDefault() {
      prevented = true;
    },
  });
  assert.equal(prevented, false, 'Unmodified repeated Enter belongs to the multiline editor');
  h.input.emit('keydown', {
    key: 'Enter',
    ctrlKey: true,
    repeat: true,
    preventDefault() {
      prevented = true;
    },
  });
  assert.equal(prevented, true, 'Repeated Apply must not place another occurrence');
  h.input.emit('compositionstart');
  await h.tool.commit(true);
  assert.equal(h.counts().applied, 0);
  assert.equal(h.apply.disabled, true);
  h.input.emit('compositionend');
  await until(() => !h.apply.disabled);
  h.tool.key({ key: 'Enter', repeat: true, preventDefault() {} });
  assert.equal(h.counts().applied, 0);
});
