/** Captured read-only tracing rejects stale callbacks and never substitutes a new selection. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import vm from 'node:vm';
import ts from 'typescript';
class Node {
  children = [];
  dataset = {};
  listeners = {};
  hidden = false;
  disabled = false;
  constructor(tag, text = '') {
    this.tag = tag;
    this.textContent = text;
  }
  append(...children) {
    this.children.push(...children);
  }
  replaceChildren(...children) {
    this.children = children;
  }
  addEventListener(name, callback) {
    this.listeners[name] = callback;
  }
  click() {
    this.listeners.click?.();
  }
}
async function compile(file, imports) {
  const exports = {};
  vm.runInNewContext(
    ts.transpileModule(await readFile(new URL(`../src/${file}.ts`, import.meta.url), 'utf8'), {
      compilerOptions: { module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2022 },
    }).outputText,
    { exports, structuredClone, require: (id) => imports[id] },
  );
  return exports;
}
const { ConnectionTracePanel } = await compile('workspace/connection-trace-panel', {
  '../shared/controls/ui': { element: (tag, cls, text) => new Node(tag, text) },
});
function setup() {
  const shell = {
    reportPane: new Node('section'),
    reportTitle: new Node('h2'),
    reportBody: new Node('div'),
  };
  let snapshot = { project_handle: 'p', revision: { epoch: 'e', sequence: '1' } },
    blocked = false;
  const calls = [];
  const report = {
    project_handle: 'p',
    revision: structuredClone(snapshot.revision),
    seed: { kind: 'conductor', id: 'wire' },
    members: [
      {
        target: { kind: 'terminal', id: 't' },
        label: 'X : 1',
        detail: '1 attached end',
        locations: [{ target: { kind: 'anchor', id: 'a' }, sheet: 's', label: 'S1' }],
      },
    ],
  };
  const panel = new ConnectionTracePanel({
    shell,
    snapshot: () => snapshot,
    context: () => ({
      revision: snapshot.revision,
      selection: [{ kind: 'device', id: 'other' }],
      view: 'v',
      sheet: 's',
      focus: 'canvas',
    }),
    blocked: () => blocked,
    refresh: async (context, mode) => calls.push(['refresh', structuredClone(context), mode]),
    locate: async (...args) => calls.push(['locate', ...args]),
    status: (message) => calls.push(['status', message]),
  });
  return {
    shell,
    panel,
    report,
    calls,
    snapshot,
    block: () => {
      blocked = true;
    },
    replace: (s) => {
      snapshot = s;
    },
  };
}
function buttons(node) {
  return [node, ...node.children.flatMap(buttons)].filter((n) => n.tag === 'button');
}
test('trace links retain exact drawing destinations and refresh the original physical seed', async () => {
  const h = setup();
  h.panel.show(h.report);
  buttons(h.shell.reportBody)
    .find((b) => b.textContent === 'Locate on S1')
    .click();
  assert.deepEqual(h.calls[0], ['locate', { kind: 'anchor', id: 'a' }, 's', h.report.revision]);
  h.snapshot.revision = { epoch: 'e', sequence: '2' };
  h.panel.sync();
  assert.equal(buttons(h.shell.reportBody).length, 1);
  buttons(h.shell.reportBody)[0].click();
  assert.deepEqual(h.calls[1][1].selection, [h.report.seed]);
  assert.deepEqual(h.calls[1][1].revision, h.snapshot.revision);
  assert.equal(h.calls[1][1].view, null);
});
test('detached trace links and refresh callbacks cannot cross revisions, projects, pending work or report lifetimes', () => {
  for (const change of ['revision', 'project', 'pending', 'report', 'definition']) {
    const h = setup();
    h.panel.show(h.report);
    const [refresh, inspect, locate] = buttons(h.shell.reportBody);
    if (change === 'revision') h.snapshot.revision = { epoch: 'e', sequence: '2' };
    if (change === 'project') h.snapshot.project_handle = 'foreign';
    if (change === 'pending') h.block();
    if (change === 'definition') h.snapshot.symbol_editor = {};
    if (change === 'report')
      h.panel.show({ ...h.report, seed: { kind: 'terminal', id: 'another' } });
    inspect.click();
    locate.click();
    assert.equal(h.calls.length, 0, change);
    if (change !== 'revision') {
      refresh.click();
      assert.equal(h.calls.length, 0, change);
    }
    h.panel.sync();
    if (change === 'project') assert.equal(buttons(h.shell.reportBody)[0].disabled, true);
  }
});
test('late trace replies are rejected after project or revision changes', () => {
  const h = setup();
  h.snapshot.revision.sequence = '2';
  h.panel.show(h.report);
  assert.equal(h.shell.reportPane.dataset.report, undefined);
  assert.match(h.calls[0][1], /document changed/);
});
let operationReply = { snapshot: 'recovered' };
const { WorkspaceOperations } = await compile('workspace/operations', {
  '../bridge/transport': {
    send: async () => operationReply,
    errorText: (e) => e.message,
    inputId: () => 1,
  },
});
test('operation lock rejects concurrent work, recovers stale state and flushes only after unlock', async () => {
  const calls = [];
  let release;
  const wait = new Promise((resolve) => {
    release = resolve;
  });
  let operations;
  operations = new WorkspaceOperations({
    apply: async (reply) => calls.push(reply.snapshot),
    changed: () => calls.push(operations.busy),
    status: (s) => calls.push(s),
    flush: async () => calls.push(`flush:${operations.busy}`),
  });
  const first = operations.run(async () => {
    await wait;
    throw { code: 'stale', message: 'original failure' };
  });
  await operations.run(async () => calls.push('must not run'));
  assert.equal(operations.busy, true);
  release();
  await first;
  assert.deepEqual(calls, [true, 'recovered', 'original failure', false, 'flush:false']);
});

test('continuity displays distinct relationships with actual participant targets and retains mode on refresh', () => {
  const h = setup();
  const report = {
    ...h.report,
    mode: 'continuity',
    relations: ['terminal_bridge', 'internal_link', 'screen_port', 'screen_bond'].map((kind) => ({
      key: `${kind}:scoped-id`,
      kind,
      label: kind,
      detail: 'Declared relation',
      participants: structuredClone(h.report.members),
    })),
  };
  report.relations[2].participants.push({
    target: { kind: 'cable', id: 'c' },
    label: 'C1',
    detail: 'Owning cable',
    locations: [],
  });
  h.panel.show(report);
  assert.equal(h.shell.reportTitle.textContent, 'Continuity trace');
  const sections = h.shell.reportBody.children.filter((n) => n.dataset.continuityRelation);
  assert.equal(sections.length, 4);
  assert.ok(buttons(sections[2]).some((b) => b.textContent === 'Inspect owning cable'));
  assert.ok(!buttons(sections[2]).some((b) => b.textContent === 'Inspect · no sheet placement'));
  assert.deepEqual(
    sections.map((n) => n.dataset.relationKind),
    ['terminal_bridge', 'internal_link', 'screen_port', 'screen_bond'],
  );
  buttons(sections[0])
    .find((b) => b.textContent === 'Locate on S1')
    .click();
  assert.deepEqual(h.calls[0], ['locate', { kind: 'anchor', id: 'a' }, 's', h.report.revision]);
  h.snapshot.revision = { epoch: 'e', sequence: '2' };
  h.panel.sync();
  buttons(h.shell.reportBody)[0].click();
  assert.equal(h.calls[1][2], 'continuity');
  assert.deepEqual(h.calls[1][1].selection, [h.report.seed]);
});
test('relationship callbacks are rejected after stale, pending, replaced or closed reports', () => {
  for (const change of ['stale', 'pending', 'closed', 'mode']) {
    const h = setup();
    h.panel.show({
      ...h.report,
      mode: 'continuity',
      relations: [
        {
          key: 'bridge:1',
          kind: 'terminal_bridge',
          label: 'Bridge',
          detail: '',
          participants: h.report.members,
        },
      ],
    });
    const section = h.shell.reportBody.children.find((n) => n.dataset.continuityRelation);
    const locate = buttons(section).find((b) => b.textContent === 'Locate on S1');
    if (change === 'stale') h.snapshot.revision.sequence = '2';
    if (change === 'pending') h.block();
    if (change === 'closed') h.shell.reportPane.hidden = true;
    if (change === 'mode') h.panel.show(h.report);
    locate.click();
    assert.equal(h.calls.length, 0, change);
  }
});

test('direct cut and ownership effects retain consequence feedback instead of being overwritten by Ready', async () => {
  try {
    for (const key of ['route_cut', 'ownership']) {
      operationReply = { [key]: { token: 'captured' } };
      const messages = [];
      const operations = new WorkspaceOperations({
        apply: async () => messages.push('Applied · undo restores cable and numbering'),
        changed() {},
        status: (text) => messages.push(text),
        flush: async () => {},
      });
      await operations.dispatch('drawing.selection.delete', {});
      assert.deepEqual(messages, ['Applied · undo restores cable and numbering']);
    }
  } finally {
    operationReply = { snapshot: 'recovered' };
  }
});
