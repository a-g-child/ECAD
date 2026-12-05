/** Cable appearance and selected-span nudges use the normal inspector and geometry tools. */
import assert from 'node:assert/strict';
import { menuCommand } from './command-surface.mjs';
import { exposeDrawingPoints } from './drawing-pointer.mjs';
export async function exerciseCableEditingParity({
  p,
  snapshot,
  current,
  world,
  drag,
  until,
  cable,
}) {
  const row = async () =>
    (await snapshot()).scene.find(
      (r) => r.target.kind === 'cable' && r.target.id === cable.target.id,
    );
  const before = await row();
  const colour = p.locator('#property-drawing_colour');
  await colour.waitFor();
  await colour.fill('#e03070');
  await colour.press('Enter');
  await until(async () => (await row()).colour === '#e03070');
  const style = p.getByRole('combobox', { name: 'Line style', exact: true });
  await style.selectOption('dash_dot');
  await p.locator('.canvas').focus();
  await until(async () => (await row()).line_pattern === 'dash_dot');
  const width = p.locator('#property-stroke_width');
  await width.fill('0.75 mm');
  await width.press('Enter');
  await until(async () => (await row()).width === 0.75);
  assert.deepEqual((await row()).points, before.points);
  await menuCommand(p, 'Edit', 'document.undo');
  await until(async () => (await row()).width === before.width);
  await menuCommand(p, 'Edit', 'document.redo');
  await until(async () => (await row()).width === 0.75);
  // Choose two original cable spans, then drag them through one common offset.
  const original = await current();
  const midpoint = (i) => original[i].map((v, axis) => (v + original[i + 1][axis]) / 2);
  await exposeDrawingPoints(p, [...original]);
  for (const i of [0, 1]) {
    const q = await world(midpoint(i));
    await p.keyboard.down('Alt');
    await p.mouse.click(q.x, q.y);
    await p.keyboard.up('Alt');
    // Selecting a span must keep the complete cable ink visible beneath its overlay.
    const ink = p.locator(
      `.canvas [data-object="cable:${cable.target.id}"].route-section-parent polyline.ink`,
    );
    await ink.waitFor({ state: 'attached' });
    await until(
      async () =>
        (await ink.evaluate((node) => getComputedStyle(node).stroke)) === 'rgb(224, 48, 112)',
    );
    assert.equal(await ink.getAttribute('points'), original.map((p) => p.join(',')).join(' '));
  }
  const markers = p.locator('.route-multi-section-overlay .route-section-selected');
  await until(async () => (await markers.count()) === 2);
  const from = midpoint(1),
    to = [from[0], from[1] + 5];
  await drag(from, to);
  await until(async () => JSON.stringify(await current()) !== JSON.stringify(original));
  const changed = await current();
  assert.deepEqual(changed[0], original[0]);
  assert.deepEqual(changed.at(-1), original.at(-1));
  assert.equal((await row()).colour, '#e03070');
  assert.equal((await row()).line_pattern, 'dash_dot');
  await menuCommand(p, 'Edit', 'document.undo');
  await until(async () => JSON.stringify(await current()) === JSON.stringify(original));
  await until(
    async () => await p.getByRole('button', { name: 'Save project', exact: true }).isEnabled(),
  );
  await until(
    async () =>
      (await p
        .locator(`.canvas [data-object="cable:${cable.target.id}"] polyline.ink`)
        .getAttribute('points')) === original.map((p) => p.join(',')).join(' '),
  );
  // Clear transient span indices before selecting the original spans again.
  if (await markers.count()) {
    await p.locator('.canvas').focus();
    await p.keyboard.press('Escape');
    await until(async () => (await markers.count()) === 0);
  }
  await exposeDrawingPoints(p, original);
  for (const i of [0, 1]) {
    const q = await world(midpoint(i));
    await p.keyboard.down('Alt');
    await p.mouse.click(q.x, q.y);
    await p.keyboard.up('Alt');
  }
  await until(async () => (await markers.count()) === 2).catch(async (error) => {
    throw new Error(
      JSON.stringify({
        markers: await markers.count(),
        status: await p.locator('.statusbar').textContent(),
        points: await current(),
        selected: await p
          .locator('svg.drawing g.selected[data-object]')
          .evaluateAll((nodes) => nodes.map((n) => n.dataset.object)),
        errors: p.errors,
      }),
      { cause: error },
    );
  });
  await menuCommand(p, 'Edit', 'drawing.route.edit_segment');
  const panel = p.locator('.route-segment-bar');
  await panel.getByRole('textbox', { name: 'Segment group Y (µm)', exact: true }).fill('5000');
  await until(
    async () => await panel.getByRole('button', { name: 'Apply', exact: true }).isEnabled(),
  );
  await panel.getByRole('button', { name: 'Apply', exact: true }).click();
  await panel.waitFor({ state: 'hidden' });
  await until(async () => JSON.stringify(await current()) !== JSON.stringify(original));
  if (await markers.count()) {
    await p.locator('.canvas').focus();
    await p.keyboard.press('Escape');
  }
  assert.equal(await markers.count(), 0);
  assert.deepEqual(p.errors, []);
}
