import { menuCommand } from './command-surface.mjs';
/** Alt-click span groups move through the real closed Rust proposal and exact history. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { resolve } from 'node:path';
import { parallelWireFixture } from './parallel-wire-spacing.mjs';
import { exposeDrawingPoints } from './drawing-pointer.mjs';
export function registerMultiWireNudge({
  page,
  setup,
  snapshot,
  until,
  project,
  replaceProject,
  world,
  undo,
  redo,
  root,
}) {
  test('Alt-click wire segments nudge together with fixed pins, cancellation and exact group undo', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    let p;
    try {
      p = await setup(true);
      await p.locator('.quick-access [data-action="document.save"]').click();
      await until(async () => !(await snapshot(p)).dirty);
      const saved = JSON.parse(await readFile(project(), 'utf8'));
      await p.close();
      await replaceProject(parallelWireFixture(saved));
      p = await page({ electrical: false });
      await exposeDrawingPoints(p, [
        [25, 0],
        [180, 65],
      ]);
      const before = await snapshot(p);
      const routes = before.scene.filter((r) => r.target.kind === 'route');
      assert.equal(routes.length, 3);
      const alt = async (y) => {
        const q = await world(p, 100, y);
        await p.keyboard.down('Alt');
        await p.mouse.click(q.x, q.y);
        await p.keyboard.up('Alt');
      };
      const markers = p.locator('.route-multi-section-overlay .route-section-selected');
      for (const y of [10, 20, 30]) await alt(y);
      await until(async () => (await markers.count()) === 3);
      await alt(20);
      assert.equal(await markers.count(), 2);
      await alt(20);
      assert.equal(await markers.count(), 3);
      assert.deepEqual((await snapshot(p)).revision, before.revision);
      const deletion = p.locator('#ribbon-panel-drawing [data-action="drawing.selection.delete"]');
      await until(async () => await deletion.isDisabled());
      await p.locator('.canvas').focus();
      await p.keyboard.press('Delete');
      assert.deepEqual((await snapshot(p)).scene, before.scene);
      // The latest release position must survive an outstanding preview.
      let delayed = false;
      await p.route('**/bridge', async (route) => {
        const r = route.request().postDataJSON();
        if (r.type === 'route_segment' && r.request.operation === 'preview' && !delayed) {
          delayed = true;
          await new Promise((resolve) => setTimeout(resolve, 150));
        }
        await route.continue();
      });
      const a = await world(p, 100, 20),
        b = await world(p, 100, 25);
      await p.mouse.move(a.x, a.y);
      await p.mouse.down();
      await p.mouse.move(a.x, b.y - 3, { steps: 3 });
      await p.mouse.move(b.x, b.y, { steps: 3 });
      await until(
        async () =>
          (await p.locator('svg.drawing .move-preview[data-object^="route:"]').count()) === 3,
      );
      assert.deepEqual((await snapshot(p)).scene, before.scene);
      await p.mouse.up();
      await until(async () => (await snapshot(p)).revision.sequence !== before.revision.sequence);
      await p.unroute('**/bridge');
      const after = await snapshot(p);
      for (const [i, route] of routes.entries()) {
        const row = after.scene.find(
          (r) => r.target.kind === 'route' && r.target.id === route.target.id,
        );
        const y = 10 + i * 10;
        assert.deepEqual(row.points, [
          [50, y],
          [50, y + 5],
          [150, y + 5],
          [150, y],
        ]);
        assert.equal(row.route_conductor, route.route_conductor);
      }
      assert.deepEqual(after.objects, before.objects);
      assert.equal(await markers.count(), 0);
      await p.screenshot({ path: resolve(root, 'target/ui/multi-wire-nudge.png') });
      await undo(p);
      await until(
        async () => JSON.stringify((await snapshot(p)).scene) === JSON.stringify(before.scene),
      );
      await redo(p);
      await until(
        async () => JSON.stringify((await snapshot(p)).scene) === JSON.stringify(after.scene),
      );
      await until(
        async () => !(await p.locator('.quick-access [data-action="document.save"]').isDisabled()),
      );
      // A cancelled second group drag leaves the exact committed geometry and revision intact.
      for (const y of [15, 25, 35]) await alt(y);
      await until(async () => (await markers.count()) === 3);
      const c = await world(p, 100, 25),
        d = await world(p, 100, 30);
      await p.mouse.move(c.x, c.y);
      await p.mouse.down();
      await p.mouse.move(d.x, d.y, { steps: 5 });
      await until(
        async () =>
          (await p.locator('svg.drawing .move-preview[data-object^="route:"]').count()) === 3,
      );
      const revision = (await snapshot(p)).revision;
      await p.keyboard.press('Escape');
      await p.mouse.up();
      await until(async () => (await p.locator('svg.drawing .move-preview').count()) === 0);
      assert.deepEqual((await snapshot(p)).scene, after.scene);
      assert.deepEqual((await snapshot(p)).revision, revision);
      assert.equal(await markers.count(), 3);
      await p.keyboard.press('Escape');
      assert.equal(await markers.count(), 0);
      // Numeric editing uses the same registered action and captured group.
      for (const y of [15, 25, 35]) await alt(y);
      await menuCommand(p, 'Edit', 'drawing.route.edit_segment');
      const bar = p.locator('.route-segment-bar');
      await bar.waitFor();
      assert.equal(
        await bar.getByRole('combobox', { name: 'Wire segment', exact: true }).isDisabled(),
        true,
      );
      await bar.getByRole('textbox', { name: 'Segment group Y (µm)', exact: true }).fill('5000');
      await until(
        async () => !(await bar.getByRole('button', { name: 'Apply', exact: true }).isDisabled()),
      );
      await bar.getByRole('button', { name: 'Apply', exact: true }).click();
      await bar.waitFor({ state: 'hidden' });
      const numeric = await snapshot(p);
      for (const [i, route] of routes.entries()) {
        const row = numeric.scene.find(
          (r) => r.target.kind === 'route' && r.target.id === route.target.id,
        );
        assert.equal(row.points[1][1], 20 + i * 10);
      }
      await undo(p);
      await until(
        async () => JSON.stringify((await snapshot(p)).scene) === JSON.stringify(after.scene),
      );
      assert.deepEqual(p.errors, []);
    } finally {
      if (p && !p.isClosed()) await p.close();
      await replaceProject(original);
    }
  });
}
