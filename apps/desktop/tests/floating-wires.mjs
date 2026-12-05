/** Floating wire creation and drag-to-click continuation against the real Rust bridge. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { placeTestLabel } from './global-label-placement.mjs';
import { exposeDrawingPoints } from './drawing-pointer.mjs';
export function registerFloatingWires({
  setup,
  begin,
  click,
  world,
  snapshot,
  until,
  routes,
  undo,
  redo,
  project,
  replaceProject,
}) {
  test('Global labels snap to the sheet grid and accept a dragged wire end', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const p = await setup();
    try {
      await placeTestLabel(p, [115.45, 65.3], 'REMOTE');
      const [free] = (await snapshot(p)).global_labels;
      assert.deepEqual(free.attachment, { kind: 'free', x: '115000', y: '65000' });
      await p.getByRole('tab', { name: 'Drawing', exact: true }).click();
      const before = routes(await snapshot(p));
      await begin(p);
      await click(p, 45, 25);
      await click(p, 85, 60);
      await p.keyboard.press('Enter');
      await until(async () => routes(await snapshot(p)).length === before.length + 1);
      const route = routes(await snapshot(p)).find(
        (r) => !before.some((old) => old.target.id === r.target.id),
      );
      const grip = p.locator(
        `.route-free-ends [data-object="route:${route.target.id}"] [data-route-end="B"]`,
      );
      await exposeDrawingPoints(p, [route.points.at(-1), [120, 65]]);
      const gripBox = await grip.boundingBox();
      const labelBox = await p.locator('[data-free-label]').boundingBox();
      await p.mouse.move(gripBox.x + gripBox.width / 2, gripBox.y + gripBox.height / 2);
      await p.mouse.down();
      await p.mouse.move(labelBox.x + labelBox.width / 2, labelBox.y + labelBox.height / 2, {
        steps: 6,
      });
      await p.mouse.up();
      await until(async () => (await snapshot(p)).global_labels[0].attachment.kind === 'wire');
      const after = await snapshot(p);
      assert.equal(after.global_labels[0].attachment.route, route.target.id);
      assert.deepEqual(
        routes(after)
          .find((r) => r.target.id === route.target.id)
          .points.at(-1),
        [115, 65],
      );
      await undo(p);
      await until(async () => (await snapshot(p)).global_labels[0].attachment.kind === 'free');
      assert.deepEqual(
        routes(await snapshot(p)).find((r) => r.target.id === route.target.id).points,
        route.points,
      );
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
  test('floating wires start without dialogs and free-end dragging releases into click routing', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const p = await setup();
    try {
      const before = await snapshot(p);
      await begin(p);
      assert.equal(await p.getByRole('dialog', { name: 'Draw wire', exact: true }).count(), 0);
      await click(p, 110, 60);
      await click(p, 115, 65);
      await p.keyboard.press('Enter');
      await until(async () => routes(await snapshot(p)).length === routes(before).length + 1);
      const created = await snapshot(p);
      const wire = routes(created).find(
        (r) => !routes(before).some((old) => old.target.id === r.target.id),
      );
      assert.deepEqual(wire.route_free_ends, [true, true]);
      const current = async () =>
        routes(await snapshot(p)).find((r) => r.target.id === wire.target.id);
      await until(
        async () => await p.getByRole('button', { name: 'Save project', exact: true }).isEnabled(),
      );
      await exposeDrawingPoints(p, [
        [110, 60],
        [145, 85],
      ]);
      const drag = async (end, to) => {
        const grip = p.locator(
          `.route-free-ends [data-object="route:${wire.target.id}"] [data-route-end="${end}"]`,
        );
        const box = await grip.boundingBox();
        await p.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
        const hint = p.locator('.wire-selection-hint');
        await hint.waitFor();
        assert.equal(await hint.innerText(), `Free end ${end} · drag to continue wiring`);
        await p.mouse.down();
        await hint.waitFor({ state: 'hidden' });
        const screen = await world(p, ...to);
        await p.mouse.move(screen.x, screen.y, { steps: 5 });
        await p.mouse.up();
        await p.locator('svg[data-wire-tool="continue"]').waitFor();
        await until(
          async () => await p.getByRole('button', { name: 'Back', exact: true }).isEnabled(),
        );
      };
      await drag('B', [125, 75]);
      assert.deepEqual((await snapshot(p)).revision, created.revision);
      // Move with no held button, then accept another bend and finish floating.
      await click(p, 140, 80);
      await p.keyboard.press('Enter');
      await until(async () => (await current()).points.at(-1)[0] === 140);
      const extended = await snapshot(p);
      assert.deepEqual((await current()).points.at(-1), [140, 80]);
      assert.deepEqual(extended.objects, created.objects);
      assert.deepEqual((await current()).points.slice(0, wire.points.length), wire.points);
      await undo(p);
      await until(
        async () => JSON.stringify((await snapshot(p)).scene) === JSON.stringify(created.scene),
      );
      await redo(p);
      await until(
        async () => JSON.stringify((await snapshot(p)).scene) === JSON.stringify(extended.scene),
      );
      await until(
        async () => await p.getByRole('button', { name: 'Save project', exact: true }).isEnabled(),
      );
      const beforeCancel = await snapshot(p);
      await drag('A', [105, 70]);
      await p.keyboard.press('Escape');
      await p.locator('svg[data-wire-tool]').waitFor({ state: 'detached' });
      assert.deepEqual((await snapshot(p)).scene, extended.scene);
      assert.deepEqual((await snapshot(p)).revision, beforeCancel.revision);
      await until(
        async () => await p.getByRole('button', { name: 'Save project', exact: true }).isEnabled(),
      );
      await begin(p);
      await click(p, 110, 60);
      const last = await world(p, 115, 65);
      await p.keyboard.down('Alt');
      await p.mouse.dblclick(last.x, last.y);
      await p.keyboard.up('Alt');
      await until(async () => routes(await snapshot(p)).length === routes(extended).length + 1);
      const second = routes(await snapshot(p)).find(
        (r) => !routes(extended).some((old) => old.target.id === r.target.id),
      );
      assert.deepEqual(second.route_free_ends, [true, true]);
      assert.deepEqual(second.points.at(-1), [115, 65]);
      await undo(p);
      await until(
        async () => JSON.stringify((await snapshot(p)).scene) === JSON.stringify(extended.scene),
      );
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
}
