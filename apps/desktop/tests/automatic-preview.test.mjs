/** Actual form controller regressions for automatic, closed, latest-value Apply. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import vm from 'node:vm';
import ts from 'typescript';
async function compile(file, imports = {}, globals = {}) {
  const exports = {};
  vm.runInNewContext(
    ts.transpileModule(await readFile(new URL(`../src/${file}.ts`, import.meta.url), 'utf8'), {
      compilerOptions: { module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2022 },
    }).outputText,
    { exports, require: (name) => imports[name], ...globals },
  );
  return exports;
}
const queue = await compile('shared/tools/preview-queue');
const automatic = await compile('shared/tools/automatic-preview', { './preview-queue': queue });
const deferred = () => {
  let resolve, reject;
  const promise = new Promise((yes, no) => {
    resolve = yes;
    reject = no;
  });
  return { promise, resolve, reject };
};
const tick = async (condition) => {
  for (let n = 0; n < 100; n++) {
    if (condition()) return;
    await Promise.resolve();
  }
  assert.fail('Controller did not settle');
};
class Node {
  children = [];
  listeners = {};
  attributes = {};
  value = '';
  checked = false;
  disabled = false;
  textContent = '';
  open = false;
  append(...children) {
    this.children.push(...children);
  }
  replaceChildren(...children) {
    this.children = children;
  }
  setAttribute(name, value) {
    this.attributes[name] = value;
  }
  addEventListener(name, fn) {
    (this.listeners[name] ??= []).push(fn);
  }
  emit(name, fields = {}) {
    for (const fn of this.listeners[name] ?? []) fn({ preventDefault() {}, ...fields });
  }
  showModal() {
    this.open = true;
  }
  close() {
    this.open = false;
  }
}
async function fixture() {
  const requests = [],
    applied = [],
    statuses = [];
  let override = null,
    serial = 0,
    input = 0;
  const document = { body: new Node() };
  const respond = async (r) => {
    if (r.request.operation !== 'preview') return {};
    if (r.request.options.start === 'invalid') throw new Error('Invalid exact number');
    return {
      wire_numbering: {
        review: r.request.review,
        token: `closed:${++serial}:${r.request.options.start}`,
        changed: '1',
        rows: [],
      },
    };
  };
  const module = await compile(
    'editors/sheet/wire-numbering-tool',
    {
      '../../shared/tools/automatic-preview': automatic,
      '../../shared/controls/ui': {
        element: (_tag, _cls, text = '') => Object.assign(new Node(), { textContent: text }),
      },
      '../../shared/controls/dialog-frame': { dialogFrame() {} },
      '../../bridge/transport': {
        inputId: () => String(++input),
        errorText: (e) => e.message,
        send: async (request) => {
          requests.push(structuredClone(request));
          return override ? override(request, respond) : respond(request);
        },
      },
    },
    { document },
  );
  const tool = new module.WireNumberingTool({
    apply: async (r) => applied.push(r),
    controls() {},
    status: (s) => statuses.push(s),
  });
  return {
    tool,
    requests,
    applied,
    statuses,
    override: (fn) => {
      override = fn;
    },
    begin: (review = 'review-a') => tool.begin({ review, rows: [], changed: '0' }),
  };
}
test('numbering validates automatically, preserves exact strings and Apply drains the latest edit once', async () => {
  const f = await fixture();
  f.begin();
  await f.tool.automatic.drain();
  assert.ok(f.tool.token);
  const held = deferred();
  f.override((r, respond) =>
    r.request.operation === 'preview' ? held.promise.then(() => respond(r)) : respond(r),
  );
  f.tool.start.value = '9007199254740993';
  f.tool.start.emit('input');
  await tick(() => f.requests.at(-1)?.request.options?.start === '9007199254740993');
  f.tool.start.value = '9007199254740994';
  f.tool.start.emit('input');
  assert.equal(f.tool.token, null);
  assert.equal(f.tool.applyButton.disabled, false);
  f.tool.applyButton.emit('click');
  f.tool.applyButton.emit('click');
  assert.equal(f.tool.start.disabled, true);
  assert.equal(f.requests.filter((r) => r.request.operation === 'commit').length, 0);
  held.resolve();
  await tick(() => f.applied.length === 1);
  const commits = f.requests.filter((r) => r.request.operation === 'commit');
  assert.equal(commits.length, 1);
  assert.match(commits[0].request.token, /9007199254740994$/);
  assert.equal(f.tool.active, false);
});
test('invalid automatic previews revoke tokens, retain raw input and recover without another Preview action', async () => {
  const f = await fixture();
  f.begin();
  await f.tool.automatic.drain();
  f.tool.start.value = 'invalid';
  f.tool.start.emit('input');
  await f.tool.automatic.drain();
  assert.equal(f.tool.start.value, 'invalid');
  assert.equal(f.tool.token, null);
  assert.equal(f.tool.applyButton.disabled, true);
  assert.match(f.tool.error.textContent, /Invalid exact/);
  await f.tool.commit();
  assert.equal(f.applied.length, 0);
  f.tool.start.value = '12';
  f.tool.start.emit('input');
  await f.tool.automatic.drain();
  assert.ok(f.tool.token);
  assert.equal(f.tool.error.textContent, '');
});
test('composition suppresses pending replies and Enter/Apply until the completed field is validated', async () => {
  const f = await fixture();
  f.begin();
  await f.tool.automatic.drain();
  const held = deferred();
  f.override((r, respond) =>
    r.request.operation === 'preview' ? held.promise.then(() => respond(r)) : respond(r),
  );
  f.tool.start.value = '3';
  f.tool.start.emit('input');
  await Promise.resolve();
  f.tool.dialog.emit('compositionstart');
  f.tool.start.value = '4';
  f.tool.start.emit('input');
  held.resolve();
  await f.tool.automatic.drain();
  assert.equal(f.tool.token, null);
  assert.equal(f.tool.applyButton.disabled, true);
  f.tool.applyButton.emit('click');
  await Promise.resolve();
  assert.equal(f.applied.length, 0);
  f.override(null);
  f.tool.dialog.emit('compositionend');
  await f.tool.automatic.drain();
  assert.match(f.tool.token, /:4$/);
});
test('a replaced form ignores late failures and cancellation drains before releasing its own review', async () => {
  const f = await fixture();
  f.begin();
  await f.tool.automatic.drain();
  const held = deferred();
  f.override((r, respond) =>
    r.request.operation === 'preview' && r.request.review === 'review-a'
      ? held.promise
      : respond(r),
  );
  f.tool.start.value = '2';
  f.tool.start.emit('input');
  await Promise.resolve();
  f.tool.clear();
  f.begin('review-b');
  held.reject(new Error('Obsolete failure'));
  await f.tool.automatic.drain();
  assert.ok(f.tool.token);
  assert.equal(f.tool.error.textContent, '');
  f.tool.cancelButton.emit('click');
  await tick(() => !f.tool.active);
  assert.equal(f.requests.at(-1).request.review, 'review-b');
  assert.equal(f.requests.at(-1).request.operation, 'cancel');
});
