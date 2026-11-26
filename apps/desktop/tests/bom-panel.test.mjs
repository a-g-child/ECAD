/** Current report exports and inspection retain captured document identity and reject stale controls. */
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
  setAttribute() {}
  get firstElementChild() {
    return this.children[0];
  }
  addEventListener(name, callback) {
    this.listeners[name] = callback;
  }
  click() {
    this.listeners.click?.();
  }
}
const exports = {};
vm.runInNewContext(
  ts.transpileModule(
    await readFile(new URL('../src/workspace/bom-panel.ts', import.meta.url), 'utf8'),
    { compilerOptions: { module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2022 } },
  ).outputText,
  {
    exports,
    structuredClone,
    require: () => ({ element: (tag, cls, text) => new Node(tag, text) }),
  },
);
function fixture() {
  let blocked = false;
  const snapshot = { project_handle: 'project-a', revision: { epoch: 'e', sequence: '1' } },
    calls = [];
  const shell = {
    reportPane: new Node('section'),
    reportTitle: new Node('strong'),
    reportBody: new Node('div'),
  };
  const report = {
    ...structuredClone(snapshot),
    kind: 'devices',
    quantities: [],
    rows: [
      {
        target: { kind: 'device', id: 'device-a' },
        designation: 'Same name',
        scope: 'Scope',
        manufacturer: '',
        order_code: '',
        source: '',
        status: 'Unassigned',
        details: ['Generic equipment'],
      },
    ],
  };
  const panel = new exports.BomPanel({
    shell,
    snapshot: () => snapshot,
    context: () => ({
      revision: snapshot.revision,
      selection: [{ kind: 'conductor', id: 'later-selection' }],
      view: null,
      sheet: null,
    }),
    blocked: () => blocked,
    invoke: async (...args) => calls.push(['action', ...args]),
    locate: async (...args) => calls.push(['locate', ...args]),
    status() {},
  });
  panel.show(report);
  const walk = (n) => [n, ...n.children.flatMap(walk)],
    button = (name) =>
      walk(shell.reportBody).find((n) => n.tag === 'button' && n.textContent === name);
  return {
    panel,
    shell,
    report,
    snapshot,
    calls,
    button,
    block: (value) => {
      blocked = value;
    },
  };
}
test('pending and stale BOM callbacks cannot export or inspect; refresh uses the current revision without adopting later selection', () => {
  const h = fixture(),
    exportButton = h.button('Export BOM CSV'),
    inspect = h.button('Inspect'),
    refresh = h.button('Refresh BOM');
  h.block(true);
  exportButton.click();
  inspect.click();
  refresh.click();
  assert.equal(h.calls.length, 0);
  h.block(false);
  h.snapshot.revision = { epoch: 'e', sequence: '2' };
  exportButton.click();
  inspect.click();
  assert.equal(h.calls.length, 0);
  refresh.click();
  assert.equal(h.calls[0][1], 'reports.bom.devices');
  assert.equal(h.calls[0][2].revision.sequence, '2');
  assert.equal(h.calls[0][2].selection.length, 0);
});
test('closed, foreign and replaced BOM controls never export another report or navigate its occurrence', () => {
  for (const change of ['closed', 'foreign', 'replaced']) {
    const h = fixture(),
      exportButton = h.button('Export BOM CSV'),
      inspect = h.button('Inspect'),
      refresh = h.button('Refresh BOM');
    if (change === 'closed') h.shell.reportPane.hidden = true;
    if (change === 'foreign') h.snapshot.project_handle = 'project-b';
    if (change === 'replaced') h.panel.show({ ...h.report, kind: 'cables' });
    exportButton.click();
    inspect.click();
    refresh.click();
    assert.equal(h.calls.length, 0, change);
  }
});
