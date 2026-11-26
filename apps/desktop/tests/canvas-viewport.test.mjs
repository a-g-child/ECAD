/** Pure camera projection checks: Fit reserves overlays without changing world geometry. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import vm from 'node:vm';
import ts from 'typescript';
const source = await readFile(
  new URL('../src/workspace/canvas-viewport.ts', import.meta.url),
  'utf8',
);
const context = { exports: {} };
vm.runInNewContext(
  ts.transpileModule(source, { compilerOptions: { module: ts.ModuleKind.CommonJS } }).outputText,
  context,
);
const fit = context.exports.fitCanvasBox;
for (const [name, canvas, safe] of [
  ['narrow inspecting', { width: 960, height: 585 }, { x: 252, y: 112, width: 388, height: 417 }],
  ['large drafting', { width: 1920, height: 1025 }, { x: 252, y: 112, width: 1624, height: 857 }],
  [
    'asymmetric collapsed panes',
    { width: 1360, height: 825 },
    { x: 44, y: 112, width: 996, height: 657 },
  ],
]) {
  test(`Fit keeps portrait and landscape content inside ${name} overlays`, () => {
    for (const world of [
      [-10, -10, 317, 230],
      [-5, -15, 120, 300],
    ]) {
      const original = [...world];
      const box = fit(world, canvas, safe);
      const scale = canvas.width / box[2];
      assert.ok(Math.abs(canvas.height / box[3] - scale) < 1e-10);
      const left = (world[0] - box[0]) * scale;
      const top = (world[1] - box[1]) * scale;
      const right = left + world[2] * scale;
      const bottom = top + world[3] * scale;
      assert.ok(left >= safe.x - 1e-8 && right <= safe.x + safe.width + 1e-8);
      assert.ok(top >= safe.y - 1e-8 && bottom <= safe.y + safe.height + 1e-8);
      assert.ok(Math.abs((left + right) / 2 - safe.x - safe.width / 2) < 1e-8);
      assert.ok(Math.abs((top + bottom) / 2 - safe.y - safe.height / 2) < 1e-8);
      assert.deepEqual(world, original);
    }
  });
}
test('unmounted canvases retain their existing camera instead of installing non-finite geometry', () => {
  const world = [-10, -10, 317, 230];
  assert.deepEqual(
    Array.from(fit(world, { width: 0, height: 0 }, { x: 0, y: 0, width: 0, height: 0 })),
    world,
  );
});
