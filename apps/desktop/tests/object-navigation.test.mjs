/** Captured physical-source navigation and operation-queue handoff without native services. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import vm from 'node:vm';
import ts from 'typescript';
const keyOf = (target) => `${target.kind}:${target.id}`;
class Node {
  children = [];
  listeners = {};
  dataset = {};
  attributes = {};
  open = false;
  focuses = 0;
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
  append(...nodes) {
    this.children.push(...nodes);
  }
  replaceChildren(...nodes) {
    this.children = nodes;
  }
  querySelectorAll(selector) {
    return this.children.filter(
      (node) =>
        node.tag === 'button' &&
        (selector.includes('data-object') ? node.dataset.object : node.dataset.destination),
    );
  }
  querySelector() {
    return this.children.find((node) => node.tag === 'button');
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
    this.emit('focus');
  }
}
const source = await readFile(
  new URL('../src/workspace/object-navigation.ts', import.meta.url),
  'utf8',
);
const target = (kind, id) => ({ kind, id });
async function setup() {
  let context = {
    revision: { epoch: 'e', sequence: '1' },
    selection: [target('device', 'd')],
    view: 'v',
    sheet: 's',
    focus: 'tree',
  };
  let busy = false,
    blocked = false,
    running = Promise.resolve();
  const app = new Node('app'),
    tree = new Node('nav'),
    canvas = new Node('main'),
    win = new Node('window');
  const original = new Node('button');
  original.dataset.object = 'device:d';
  tree.append(original);
  const messages = [],
    previews = [],
    sent = [],
    revealed = [];
  const exports = {};
  vm.runInNewContext(
    ts.transpileModule(source, {
      compilerOptions: { module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2022 },
    }).outputText,
    {
      exports,
      structuredClone,
      window: win,
      document: { activeElement: null },
      require: (name) =>
        name.endsWith('types')
          ? { keyOf }
          : name.endsWith('transport')
            ? {
                inputId: () => String(sent.length + 1),
                send: async (request) => {
                  sent.push(structuredClone(request));
                  return {
                    object_navigation: {
                      revision: request.context.revision,
                      target: request.target,
                      sheet: request.sheet,
                      explorer: false,
                    },
                  };
                },
              }
            : { element: (tag, cls, text) => new Node(tag, text) },
    },
  );
  const controller = new exports.ObjectNavigation({
    shell: { app, tree, canvas },
    context: () => context,
    busy: () => busy,
    blocked: () => blocked,
    run: (operation) => {
      running = (async () => {
        busy = true;
        try {
          await operation();
        } finally {
          busy = false;
          await controller.flush();
        }
      })();
      return running;
    },
    apply: async (reply) => controller.receive(reply.object_navigation),
    reveal: async (row) => revealed.push(row),
    preview: (row) => previews.push(row),
    changed: () => {},
    status: (message) => messages.push(message),
  });
  const locations = {
    context: structuredClone(context),
    label: 'Same name',
    candidates: [
      {
        target: target('anchor', 'a'),
        sheet: 's',
        view: 'v',
        label: 'Same name',
        sheet_number: '1',
        sheet_title: 'Overview',
        view_name: 'Harness',
      },
      {
        target: target('symbol', 'b'),
        sheet: 's2',
        view: 'v2',
        label: 'Same name',
        sheet_number: '1',
        sheet_title: 'Overview',
        view_name: 'Detail',
      },
    ],
  };
  return {
    controller,
    locations,
    dialog: app.children[0],
    original,
    canvas,
    previews,
    sent,
    revealed,
    messages,
    win,
    busy: (value) => {
      busy = value;
    },
    block: () => {
      blocked = true;
    },
    changeSource: () => {
      context = { ...context, selection: [target('device', 'other')] };
    },
    changeRevision: () => {
      context = { ...context, revision: { epoch: 'e', sequence: '2' } };
    },
    done: () => running,
  };
}
test('the chooser waits for the queue and owns a deep capture of its original source', async () => {
  const h = await setup();
  h.busy(true);
  h.controller.locations(h.locations);
  h.locations.label = 'Changed externally';
  h.locations.context.selection[0].id = 'changed';
  assert.equal(h.controller.active, false);
  h.busy(false);
  await h.controller.flush();
  assert.equal(h.controller.active, true);
  assert.match(h.dialog.children[0].textContent, /Same name/);
  assert.deepEqual(h.sent, []);
  assert.deepEqual(h.revealed, []);
});
test('local focus previews exact identity, remote focus leaves camera alone and cancel restores the source row', async () => {
  const h = await setup();
  h.controller.locations(h.locations);
  await h.controller.flush();
  assert.deepEqual(h.previews.at(-1), target('anchor', 'a'));
  h.dialog.children[2].focus();
  assert.equal(h.previews.at(-1), null);
  assert.match(h.dialog.children[1].attributes['aria-label'], /ID a, sheet ID s/);
  assert.match(h.dialog.children[2].attributes['aria-label'], /ID b, sheet ID s2/);
  h.dialog.close();
  assert.equal(h.original.focuses, 1);
  assert.equal(h.previews.at(-1), null);
  assert.deepEqual(h.sent, []);
  assert.deepEqual(h.revealed, []);
});
test('an explicit destination keeps the source context and navigates after the normal queue releases', async () => {
  const h = await setup();
  h.controller.locations(h.locations);
  await h.controller.flush();
  h.dialog.children[2].emit('click');
  await h.done();
  assert.equal(h.controller.active, false);
  assert.equal(h.sent.length, 1);
  assert.deepEqual(h.sent[0].context, h.locations.context);
  assert.deepEqual(h.sent[0].target, target('symbol', 'b'));
  assert.equal(h.sent[0].sheet, 's2');
  assert.deepEqual(h.revealed, [
    {
      revision: h.locations.context.revision,
      target: target('symbol', 'b'),
      sheet: 's2',
      explorer: false,
    },
  ]);
  assert.equal(h.original.focuses, 0);
});
test('delayed source/revision changes and unfinished input reject the chooser without retargeting', async () => {
  for (const change of ['changeSource', 'changeRevision', 'block']) {
    const h = await setup();
    h.busy(true);
    h.controller.locations(h.locations);
    h[change]();
    h.busy(false);
    await h.controller.flush();
    assert.equal(h.controller.active, false);
    assert.deepEqual(h.sent, []);
    assert.deepEqual(h.revealed, []);
  }
  const h = await setup();
  h.controller.locations(h.locations);
  await h.controller.flush();
  h.changeSource();
  h.controller.sync();
  assert.equal(h.controller.active, false);
  assert.deepEqual(h.sent, []);
});
test('composition/repeated activation is protected and blur cancels without choosing', async () => {
  const h = await setup();
  h.controller.locations(h.locations);
  await h.controller.flush();
  let prevented = 0;
  for (const event of [
    { isComposing: true, key: 'Enter' },
    { repeat: true, key: 'Enter' },
  ])
    h.dialog.emit('keydown', { ...event, preventDefault: () => prevented++ });
  assert.equal(prevented, 2);
  h.win.emit('blur');
  assert.equal(h.controller.active, false);
  assert.deepEqual(h.sent, []);
});
