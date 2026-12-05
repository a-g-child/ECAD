/** Exercise the same physical corner selection and radius in all three real editors. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { openSymbolEditor } from './symbol-fixture.mjs';
import { exposeDrawingPoints } from './drawing-pointer.mjs';
import { clickCommand } from './command-surface.mjs';
export function registerRoundedRectangles({
  page,
  until,
  button,
  pressAction,
  project,
  replaceProject,
}) {
  for (const workspace of ['sheet', 'symbol', 'template'])
    test(workspace + ' rectangle retains two left corners at 2 mm', async () => {
      const original = JSON.parse(await readFile(project(), 'utf8'));
      const id = '00000000000000000000000000000123';
      if (workspace === 'sheet') {
        const fixture = structuredClone(original);
        fixture.drawing.polylines.push({
          id,
          view: fixture.drawing.views[0].id,
          points_um: [
            [80000, 50000],
            [60000, 50000],
            [60000, 40000],
            [80000, 40000],
            [80000, 50000],
          ],
          appearance: fixture.drawing.routes[0].appearance,
        });
        await replaceProject(fixture);
      }
      const p = await page({ electrical: false });
      try {
        let scope = p,
          ink;
        if (workspace === 'sheet') {
          await exposeDrawingPoints(p, [[70, 40]]);
          const at = await p.locator('svg.drawing').evaluate((svg) => {
            const pt = new DOMPoint(70, 40).matrixTransform(svg.getScreenCTM());
            return [pt.x, pt.y];
          });
          await p.mouse.click(...at);
          ink = p.locator(`svg [data-object="polyline:${id}"] path.ink`);
        } else {
          await p.getByRole('tab', { name: 'Library', exact: true }).click();
          if (workspace === 'symbol') {
            await openSymbolEditor(p);
            await p.getByRole('button', { name: 'Path 1', exact: true }).click();
            ink = p.locator('#symbol-editor-panel path.symbol-stroke[data-symbol-artwork]').first();
          } else {
            await button(p, 'Drawing templates').click();
            scope = p.getByRole('region', { name: 'Drawing template editor', exact: true });
            await clickCommand(p, 'New template');
            await clickCommand(p, 'Template text and graphics');
            await scope.getByRole('button', { name: 'Add rectangle', exact: true }).click();
            await scope.getByRole('button', { name: 'Apply properties', exact: true }).click();
            await scope.getByRole('button', { name: 'Artwork 1 · rectangle', exact: true }).click();
            ink = scope.locator('svg [data-template-graphic] path').first();
          }
        }
        const upper = scope.getByRole('button', { name: 'Upper left', exact: true });
        const field = scope.getByRole('spinbutton', { name: /^Corner radius/ });
        const corners = p.getByRole('button', { name: 'Rectangle corner tools', exact: true });
        await corners.click();
        await p.getByRole('button', { name: 'Chamfer rectangle corners', exact: true }).click();
        await until(() =>
          scope
            .locator('[data-rectangle-tool="chamfer"]')
            .evaluate((el) => el === document.activeElement),
        );
        await corners.click();
        await p.getByRole('button', { name: 'Fillet rectangle corners', exact: true }).click();
        await until(() => upper.evaluate((el) => el === document.activeElement));
        await upper.click();
        await scope.getByRole('button', { name: 'Lower left', exact: true }).click();
        await field.fill('2 mm');
        if (workspace === 'template')
          await scope.getByRole('button', { name: 'Apply properties', exact: true }).click();
        else await field.press(workspace === 'symbol' ? 'ControlOrMeta+Enter' : 'Enter');
        await until(
          async () =>
            (await ink.count()) > 0 &&
            ((await ink.getAttribute('d'))?.match(/A 2 2 /g) ?? []).length === 2,
        );
        if (workspace === 'sheet') {
          await pressAction(p, 'Save project', 'Project saved');
          const saved = JSON.parse(await readFile(project(), 'utf8'));
          assert.equal(saved.schema_version, 42);
          assert.deepEqual(
            saved.drawing.polylines.find((v) => v.id === id).corner_radii_um,
            [0, 2000, 2000, 0],
          );
        }
        await clickCommand(p, 'Undo');
        await until(async () => (await ink.count()) === 0);
        await clickCommand(p, 'Redo');
        await until(async () => (await ink.count()) > 0);
        assert.deepEqual(p.errors, []);
      } finally {
        await p.close();
        await replaceProject(original);
      }
    });
}
