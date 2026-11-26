/** Closed picker selection acceptance, distinct from Shift-click toggle behavior. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import vm from 'node:vm';
import ts from 'typescript';
const keyOf = (target) => `${target.kind}:${target.id}`;
const a = { kind: 'label', id: 'a' },
  b = { kind: 'label', id: 'b' },
  c = { kind: 'anchor', id: 'c' };
const source = await readFile(
  new URL('../src/editors/sheet/sheet-selection.ts', import.meta.url),
  'utf8',
);
function setup() {
  const snapshot = {
    revision: { epoch: 'e', sequence: '1' },
    objects: [a, b, c].map((target) => ({ target, view: 'v', label: 'Same name' })),
    scene: [a, b, c].map((target) => ({ target, view: 'v' })),
  };
  let locked = false,
    pending = false,
    focus = 0,
    validate = async () => ({});
  const calls = [],
    messages = [];
  const exports = {};
  vm.runInNewContext(
    ts.transpileModule(source, {
      compilerOptions: { module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2022 },
    }).outputText,
    {
      exports,
      Map,
      Set,
      require: (name) =>
        name.endsWith('types')
          ? { keyOf }
          : {
              send: async (request) => {
                calls.push(structuredClone(request));
                return await validate();
              },
              errorText: (error) => error.message,
            },
    },
  );
  let selection;
  const context = () => ({
    revision: snapshot.revision,
    selection: selection.targets,
    view: 'v',
    sheet: 's',
    focus: 'canvas',
  });
  selection = new exports.SheetSelection({
    snapshot: () => snapshot,
    context,
    view: () => 'v',
    locked: () => locked,
    pending: () => pending,
    prepare: async () => {
      throw new Error('Picker must not complete pending fields');
    },
    openSheet: async () => {
      throw new Error('Picker must not open another sheet');
    },
    focusCanvas: () => focus++,
    located: () => {},
    changed: () => {},
    render: () => {},
    status: (message) => messages.push(message),
  });
  selection.reconcile(snapshot, false);
  selection.restore([a]);
  return {
    selection,
    snapshot,
    calls,
    messages,
    context: () => structuredClone(context()),
    focus: () => focus,
    lock: () => {
      locked = true;
    },
    pending: () => {
      pending = true;
    },
    validate: (callback) => {
      validate = callback;
    },
  };
}
test('Add preserves the original group and is idempotent for an already selected identity', async () => {
  const h = setup();
  h.selection.restore([a, b]);
  const expected = h.context();
  await h.selection.pick(b, true, expected, [a, b]);
  assert.deepEqual(Array.from(h.selection.targets), [a, b]);
  assert.equal(h.focus(), 1);
  assert.deepEqual(h.calls[0].context.selection, [a, b]);
  assert.deepEqual(h.calls[0].context.revision, expected.revision);
});
test('pointer-menu Add restores the original group; ordinary activation replaces it with the exact choice', async () => {
  const h = setup();
  h.selection.restore([c]);
  await h.selection.pick(b, true, h.context(), [a, b]);
  assert.deepEqual(Array.from(h.selection.targets), [a, b]);
  await h.selection.pick(c, false, h.context(), [a, b]);
  assert.deepEqual(Array.from(h.selection.targets), [c]);
  assert.equal(h.calls.length, 2);
});
test('invalid or stale baselines, targets, views and pending input cannot change selection', async () => {
  for (const kind of ['revision', 'selection', 'missing', 'view', 'pending', 'locked']) {
    const h = setup();
    const expected = h.context();
    let baseline = [a];
    if (kind === 'revision') expected.revision.sequence = '0';
    if (kind === 'selection') expected.selection = [b];
    if (kind === 'missing') baseline = [{ kind: 'label', id: 'unknown' }];
    if (kind === 'view') h.snapshot.objects[1].view = 'other';
    if (kind === 'pending') h.pending();
    if (kind === 'locked') h.lock();
    await h.selection.pick(b, true, expected, baseline);
    assert.deepEqual(Array.from(h.selection.targets), [a], kind);
    assert.equal(h.calls.length, 0, kind);
    assert.equal(h.focus(), 0);
  }
});
test('a delayed validation cannot overwrite a newer selection, revision or unfinished field', async () => {
  for (const kind of ['selection', 'revision', 'pending']) {
    const h = setup();
    let finish;
    h.validate(
      () =>
        new Promise((resolve) => {
          finish = resolve;
        }),
    );
    const operation = h.selection.pick(c, true, h.context(), [a]);
    if (kind === 'selection') await h.selection.choose(b, false);
    if (kind === 'revision') h.snapshot.revision = { epoch: 'e', sequence: '2' };
    if (kind === 'pending') h.pending();
    finish({});
    await operation;
    assert.deepEqual(Array.from(h.selection.targets), kind === 'selection' ? [b] : [a], kind);
    assert.equal(h.focus(), 0);
  }
});
test('a backend rejection leaves the captured group intact and reports recovery without rebasing', async () => {
  const h = setup();
  h.validate(async () => {
    throw new Error('The document changed');
  });
  await h.selection.pick(b, true, h.context(), [a]);
  assert.deepEqual(Array.from(h.selection.targets), [a]);
  assert.match(h.messages[0], /Open Select other again/);
  assert.equal(h.focus(), 0);
});

test('trace inspection preserves pending fields before and after an async identity read', async () => {
  for (const delayed of [false, true]) {
    const h = setup();
    if (delayed)
      h.validate(async () => {
        h.pending();
        return {};
      });
    else h.pending();
    await h.selection.locate(c, null, h.snapshot.revision, true);
    assert.deepEqual(Array.from(h.selection.targets), [a]);
    assert.equal(h.focus(), 0);
    assert.equal(h.calls.length, delayed ? 1 : 0);
  }
});
test('trace inspection skips field completion and selects the validated real electrical identity', async () => {
  const h = setup();
  await h.selection.locate(c, null, h.snapshot.revision, true);
  assert.deepEqual(Array.from(h.selection.targets), [c]);
  assert.equal(h.focus(), 1);
  assert.equal(h.calls.length, 1);
});

test('route sections pick horizontal vertical and diagonal legs with stable elbow ties and bounded misses', async () => {
  const exports = {};
  vm.runInNewContext(
    ts.transpileModule(
      await readFile(
        new URL('../src/editors/sheet/route-section-selection.ts', import.meta.url),
        'utf8',
      ),
      {
        compilerOptions: { module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2022 },
      },
    ).outputText,
    { exports, require: () => ({ keyOf }) },
  );
  const { pickRouteSection } = exports;
  const row = {
    target: { kind: 'route', id: 'wire' },
    points: [
      [0, 0],
      [10, 0],
      [10, 10],
      [20, 20],
    ],
  };
  for (const [point, index] of [
    [[5, 0], 0],
    [[10, 5], 1],
    [[15, 15], 2],
    [[10, 0], 0],
  ])
    assert.equal(pickRouteSection(row, point, 0).index, index);
  for (const [point, ends] of [
    [[5, 0], [row.points[1]]],
    [[10, 5], row.points.slice(1, 3)],
    [[15, 15], [row.points[2]]],
  ]) {
    const section = pickRouteSection(row, point, 0);
    assert.deepEqual(Array.from(exports.cutEndPositions(section)), ends);
  }
  const only = pickRouteSection({ ...row, points: row.points.slice(0, 2) }, [5, 0], 0);
  assert.equal(exports.cutEndPositions(only).length, 0);
  assert.match(
    exports.sectionStatus(only, { route_terminals: ['X1:1', 'X2:1'] }),
    /Cut removes drawn path · Detaches wire from X1:1 and X2:1$/,
  );
  assert.doesNotMatch(exports.sectionStatus(only, { route_terminals: [null, null] }), /Detaches/);
  const last = pickRouteSection(row, [15, 15], 0);
  assert.match(
    exports.sectionStatus(last, { route_terminals: ['X1:1', 'X2:1'] }),
    /Detaches wire from X2:1$/,
  );
  const junction = { terminal: 'loop-terminal', attached_ends: 2 };
  const loop = { route_terminals: ['J1:1', 'J1:1'], route_junctions: [junction, junction] };
  assert.match(exports.sectionStatus(only, loop), /J1:1 will have 0 connected wire ends$/);
  assert.match(exports.sectionStatus(last, loop), /J1:1 will have 1 connected wire end$/);
  const cabled = { route_cable: 'C8', route_terminals: [null, 'X2:1'] };
  assert.match(
    exports.sectionStatus(only, { route_wire_number: 'W-9' }),
    /Removes wire number W-9$/,
  );
  assert.match(exports.sectionStatus(last, { route_core_mark: '002' }), /Retains core mark 002$/);
  assert.match(
    exports.sectionStatus(only, { ...cabled, route_core_mark: '002' }),
    /Retains core mark 002/,
  );
  assert.match(exports.sectionStatus(only, cabled), /Core stays in C8 as an unplaced spare$/);
  assert.match(exports.sectionStatus(last, cabled), /Core stays in C8$/);
  assert.match(
    exports.sectionStatus(pickRouteSection(row, [10, 5], 0), cabled),
    /A-side stays in C8 · B-side \(X2:1\) becomes a standalone wire$/,
  );
  assert.equal(pickRouteSection(row, [5, 1], 1).index, 0);
  assert.equal(pickRouteSection(row, [5, 1.01], 1), null);
  assert.equal(pickRouteSection(row, [NaN, 0], 1), null);
  assert.equal(
    pickRouteSection({ ...row, target: { kind: 'polyline', id: 'path' } }, [5, 0], 1),
    null,
  );
});
