/** Explicit topology changes through the real bridge, including hidden drawing views. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
export function registerTerminationReview({
  setup,
  project,
  snapshot,
  routes,
  begin,
  click,
  until,
  replaceProject,
  undo,
}) {
  test('Wire endpoint review resolves hidden views, disconnects explicitly and restores exact routes on undo', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const p = await setup(true);
    try {
      const before = await snapshot(p);
      const old = new Set(routes(before).map((r) => r.target.id));
      await begin(p);
      await click(p, 45, 25);
      await click(p, 85, 25);
      await until(async () => routes(await snapshot(p)).some((r) => !old.has(r.target.id)));
      const wire = routes(await snapshot(p)).find((r) => !old.has(r.target.id));
      const save = async () => {
        await p.locator('.quick-access [data-action="document.save"]').click();
        await until(
          async () =>
            (await p.locator('.status-message').innerText()).includes('Project saved') &&
            !(await snapshot(p)).dirty,
        );
      };
      await save();
      const saved = JSON.parse(await readFile(project(), 'utf8'));
      const source = saved.drawing.routes.find((r) => r.id === wire.target.id);
      const conductor = saved.conductors.find((c) => c.id === source.conductor);
      const viewId = '000000000000000000000000000f9901';
      const routeId = '000000000000000000000000000f9902';
      saved.drawing.views.push({
        ...structuredClone(saved.drawing.views.find((v) => v.id === source.view)),
        id: viewId,
        name: 'Hidden review view',
      });
      const hidden = { ...structuredClone(source), id: routeId, view: viewId };
      for (let i = 0; i < 2; i++) {
        const anchor = structuredClone(
          saved.drawing.anchors.find((a) => a.id === source.anchors[i]),
        );
        anchor.id = `000000000000000000000000000f990${i + 3}`;
        anchor.view = viewId;
        saved.drawing.anchors.push(anchor);
        hidden.anchors[i] = anchor.id;
      }
      saved.drawing.routes.push(hidden);
      for (const key of ['views', 'anchors', 'routes'])
        saved.drawing[key].sort((a, b) => a.id.localeCompare(b.id));
      await replaceProject(saved);
      await p.reload();
      await p.locator('.status-message').filter({ hasText: 'Ready' }).waitFor();
      const dialog = p.getByRole('dialog', { name: 'Review wire endpoints', exact: true });
      const open = async () => {
        await click(p, 65, 25);
        await p
          .locator('summary')
          .filter({ hasText: /^Edit$/ })
          .click();
        await p
          .locator('.menu[open]')
          .getByRole('button', { name: 'Review wire endpoints', exact: true })
          .click();
        await dialog.waitFor();
      };
      const chooseRoute = (id) =>
        dialog.getByRole('combobox').and(dialog.locator(`[data-route="${id}"]`));
      await open();
      await dialog.getByText('No sheet currently places this view', { exact: true }).waitFor();
      await dialog.getByRole('combobox', { name: 'Target terminal', exact: true }).selectOption('');
      await dialog.getByRole('button', { name: 'Preview endpoint change', exact: true }).click();
      await until(async () => (await dialog.getByRole('alert').innerText()).length > 0);
      assert.equal(
        await dialog
          .getByRole('button', { name: 'Apply endpoint change', exact: true })
          .isDisabled(),
        true,
      );
      await chooseRoute(source.id).selectOption('free');
      await chooseRoute(routeId).selectOption('free');
      await dialog.getByRole('button', { name: 'Preview endpoint change', exact: true }).click();
      await until(
        async () =>
          !(await dialog
            .getByRole('button', { name: 'Apply endpoint change', exact: true })
            .isDisabled()),
      );
      await dialog.getByRole('button', { name: 'Apply endpoint change', exact: true }).click();
      await dialog.waitFor({ state: 'hidden' });
      await save();
      const disconnected = JSON.parse(await readFile(project(), 'utf8'));
      assert.equal(disconnected.conductors.find((c) => c.id === conductor.id).a, null);
      for (const id of [source.id, routeId]) {
        const r = disconnected.drawing.routes.find((r) => r.id === id);
        assert.equal(r.anchors[0], null);
        assert.deepEqual(r.points_um, saved.drawing.routes.find((r) => r.id === id).points_um);
      }
      await undo(p);
      await until(
        async () => !(await p.locator('.quick-access [data-action="document.save"]').isDisabled()),
      );
      await open();
      const other = saved.devices
        .find((d) => d.terminals.some((t) => t.id === conductor.a))
        .terminals.find((t) => t.id !== conductor.a).id;
      const target = saved.drawing.anchors.find(
        (a) => a.view === source.view && a.terminal === other,
      );
      await dialog
        .getByRole('combobox', { name: 'Target terminal', exact: true })
        .selectOption(other);
      assert.equal(await chooseRoute(source.id).inputValue(), '');
      assert.equal(await chooseRoute(routeId).locator('option').count(), 2);
      await chooseRoute(source.id).selectOption(`anchor:${target.id}`);
      await chooseRoute(routeId).selectOption('remove');
      await dialog.getByRole('button', { name: 'Preview endpoint change', exact: true }).click();
      await until(
        async () =>
          !(await dialog
            .getByRole('button', { name: 'Apply endpoint change', exact: true })
            .isDisabled()),
      );
      await dialog.getByRole('button', { name: 'Cancel', exact: true }).click();
      await dialog.waitFor({ state: 'hidden' });
      await save();
      const cancelled = JSON.parse(await readFile(project(), 'utf8'));
      assert.deepEqual(cancelled.drawing, saved.drawing);
      assert.deepEqual(cancelled.conductors, saved.conductors);
      await open();
      await dialog
        .getByRole('combobox', { name: 'Target terminal', exact: true })
        .selectOption(other);
      await chooseRoute(source.id).selectOption(`anchor:${target.id}`);
      await chooseRoute(routeId).selectOption('remove');
      await dialog.getByRole('button', { name: 'Preview endpoint change', exact: true }).click();
      await until(
        async () =>
          !(await dialog
            .getByRole('button', { name: 'Apply endpoint change', exact: true })
            .isDisabled()),
      );
      await dialog.getByRole('button', { name: 'Apply endpoint change', exact: true }).click();
      await dialog.waitFor({ state: 'hidden' });
      await save();
      const reconnected = JSON.parse(await readFile(project(), 'utf8'));
      assert.equal(reconnected.conductors.find((c) => c.id === conductor.id).a, other);
      assert.ok(!reconnected.drawing.routes.some((r) => r.id === routeId));
      assert.deepEqual(reconnected.devices, saved.devices);
      await undo(p);
      await save();
      const restored = JSON.parse(await readFile(project(), 'utf8'));
      assert.deepEqual(restored.drawing, saved.drawing);
      assert.deepEqual(restored.conductors, saved.conductors);
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
}
