/** Exercise ordered picks, exact preview commit, repeated use, cancellation and undo. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { exposeDrawingPoints } from './drawing-pointer.mjs';
export function registerLineModifications({ page, until, pressAction, project, replaceProject }) {
  test('older sampled fillet converts, edits its radius point and restores its vertices on undo', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const fixture = structuredClone(original);
    const id = '00000000000000000000000000000125';
    const points = Array.from({ length: 19 }, (_, i) => {
      const angle = ((-90 + 5 * i) * Math.PI) / 180;
      return [
        Math.round(70000 + 10000 * Math.cos(angle)),
        Math.round(50000 + 10000 * Math.sin(angle)),
      ];
    });
    fixture.drawing.polylines.push({
      id,
      view: fixture.drawing.views[0].id,
      appearance: fixture.drawing.routes[0].appearance,
      points_um: points,
    });
    await replaceProject(fixture);
    const p = await page({ electrical: false });
    try {
      const svg = p.locator('svg.drawing');
      const [x, y] = points[9].map((v) => v / 1000);
      await exposeDrawingPoints(p, [[x, y]]);
      const pos = await svg.evaluate(
        (s, [x, y]) => {
          const pt = new DOMPoint(x, y).matrixTransform(s.getScreenCTM());
          return [pt.x, pt.y];
        },
        [x, y],
      );
      await p.mouse.click(...pos);
      const convert = p.getByRole('button', {
        name: 'Convert to circular arc',
        includeHidden: true,
      });
      await convert.waitFor({ state: 'attached' });
      const closed = convert.locator('xpath=ancestor::details[not(@open)]/summary');
      if (await closed.count()) await closed.first().click();
      await convert.click();
      const handles = svg.locator('.artwork-vertex-handles circle');
      await until(() => handles.count().then((n) => n === 3));
      const grip = await handles.nth(1).boundingBox();
      const x0 = grip.x + grip.width / 2,
        y0 = grip.y + grip.height / 2;
      await p.mouse.move(x0, y0);
      await p.mouse.down();
      await p.mouse.move(x0 + 20, y0 - 10, { steps: 6 });
      await p.mouse.up();
      await until(() =>
        handles
          .nth(1)
          .getAttribute('cx')
          .then((v) => Math.abs(Number(v) - x) > 0.1),
      );
      assert.equal(Number(await handles.nth(0).getAttribute('cx')), points[0][0] / 1000);
      assert.equal(Number(await handles.nth(2).getAttribute('cy')), points.at(-1)[1] / 1000);
      await pressAction(p, 'Undo', 'Undo complete');
      const field = p.getByRole('spinbutton', { name: /^Radius point X/ });
      await field.fill('78 mm');
      await field.press('Enter');
      await until(() =>
        handles
          .nth(1)
          .getAttribute('cx')
          .then((v) => Number(v) === 78),
      );
      await pressAction(p, 'Save project', 'Project saved');
      const saved = JSON.parse(await readFile(project(), 'utf8'));
      assert.equal(saved.schema_version, 44);
      const arc = saved.drawing.polylines.find((p) => p.id === id);
      assert.equal(arc.arc, true);
      assert.deepEqual(arc.points_um, [points[0], [78000, points[9][1]], points.at(-1)]);
      await pressAction(p, 'Undo', 'Undo complete');
      await pressAction(p, 'Undo', 'Undo complete');
      await until(() => handles.count().then((n) => n === 19));
      await replaceProject(saved);
      await p.reload();
      await svg.locator(`[data-object="polyline:${id}"] path.ink`).waitFor();
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
  for (const name of ['Trim', 'Extend', 'Chamfer', 'Fillet', 'Offset']) {
    test('sheet line modification ' + name + ' uses compact settings and one undo', async () => {
      const original = JSON.parse(await readFile(project(), 'utf8'));
      const fixture = structuredClone(original);
      const a = '00000000000000000000000000000123',
        b = '00000000000000000000000000000124';
      const first = [
        [60000, 40000],
        [name === 'Extend' ? 70000 : 90000, 40000],
      ];
      const other = [
        [80000, 30000],
        [80000, 55000],
      ];
      for (const [id, points_um] of [
        [a, first],
        [b, other],
      ])
        fixture.drawing.polylines.push({
          id,
          view: fixture.drawing.views[0].id,
          points_um,
          appearance: fixture.drawing.routes[0].appearance,
        });
      await replaceProject(fixture);
      const p = await page({ electrical: false });
      try {
        const svg = p.locator('svg.drawing');
        await exposeDrawingPoints(p, [
          [65, 40],
          [80, 50],
        ]);
        const click = async (x, y) => {
          const at = await svg.evaluate(
            (svg, [x, y]) => {
              const p = new DOMPoint(x, y).matrixTransform(svg.getScreenCTM());
              return [p.x, p.y];
            },
            [x, y],
          );
          await p.mouse.click(...at);
        };
        await p.getByRole('button', { name: 'Modify lines', exact: true }).click();
        await p.getByRole('button', { name: name + ' lines', exact: true }).click();
        await until(() =>
          p
            .locator('button[data-action="drawing.line.' + name.toLowerCase() + '"]')
            .first()
            .getAttribute('aria-pressed')
            .then((v) => v === 'true'),
        );
        await click(65, 40);
        const panel = p.getByRole('group', { name: 'Line modification', exact: true });
        if (['Chamfer', 'Fillet', 'Offset'].includes(name))
          await panel.getByRole('textbox').fill('3 mm');
        await click(80, 50);
        await panel.getByRole('button', { name: 'Apply' }).click();
        await until(() => panel.count().then((n) => n === 0));
        await until(() =>
          p
            .locator('.status-message')
            .textContent()
            .then((v) => v.includes('Escape to finish')),
        );
        if (name === 'Offset') {
          await click(65, 40);
          const distance = panel.getByRole('textbox');
          assert.equal(await distance.inputValue(), '3000');
          await click(80, 50);
          await until(() => panel.getByRole('button', { name: 'Apply' }).isEnabled());
          await distance.fill('0');
          await until(() => panel.getByRole('button', { name: 'Apply' }).isDisabled());
          await distance.fill('1 mm');
          await until(() => panel.getByRole('button', { name: 'Apply' }).isEnabled());
        }
        await p.locator('.canvas').focus();
        await p.keyboard.press('Escape');
        await until(() =>
          p
            .locator('button[data-action="drawing.line.' + name.toLowerCase() + '"]')
            .first()
            .getAttribute('aria-pressed')
            .then((v) => v === 'false'),
        );
        await pressAction(p, 'Save project', 'Project saved');
        const paths = JSON.parse(await readFile(project(), 'utf8')).drawing.polylines;
        const edited = paths.find((v) => v.id === a);
        const addition = paths.find((v) => !fixture.drawing.polylines.some((f) => f.id === v.id));
        if (name === 'Trim')
          assert.deepEqual(edited.points_um, [
            [80000, 40000],
            [90000, 40000],
          ]);
        if (name === 'Extend')
          assert.deepEqual(edited.points_um, [
            [60000, 40000],
            [80000, 40000],
          ]);
        if (name === 'Offset')
          assert.deepEqual(addition.points_um, [
            [60000, 43000],
            [90000, 43000],
          ]);
        if (['Fillet', 'Chamfer'].includes(name)) {
          assert.deepEqual(edited.points_um, [
            [60000, 40000],
            [77000, 40000],
          ]);
          assert.deepEqual(paths.find((v) => v.id === b).points_um, [
            [80000, 43000],
            [80000, 55000],
          ]);
          assert.deepEqual(addition.points_um[0], [77000, 40000]);
          assert.deepEqual(addition.points_um.at(-1), [80000, 43000]);
          assert.equal(addition.points_um.length, name === 'Fillet' ? 3 : 2);
          if (name === 'Fillet') {
            assert.equal(addition.arc, true);
            const ink = svg.locator(`[data-object="polyline:${addition.id}"] path.ink`);
            assert.match(await ink.getAttribute('d'), / A /);
            await click(...addition.points_um[1].map((v) => v / 1000));
            await until(() =>
              svg
                .locator('.artwork-vertex-handles circle')
                .count()
                .then((n) => n === 3),
            );
          }
        }
        await pressAction(p, 'Undo', 'Undo complete');
        await pressAction(p, 'Save project', 'Project saved');
        const restored = JSON.parse(await readFile(project(), 'utf8')).drawing.polylines;
        assert.equal(restored.length, fixture.drawing.polylines.length);
        assert.deepEqual(restored.find((v) => v.id === a).points_um, first);
        assert.deepEqual(restored.find((v) => v.id === b).points_um, other);
        assert.deepEqual(p.errors, []);
      } catch (error) {
        throw new Error(
          String(error) +
            ' · ' +
            (await p.locator('.status-message').textContent()) +
            ' · ' +
            p.errors.join(', '),
          { cause: error },
        );
      } finally {
        await p.close();
        await replaceProject(original);
      }
    });
  }
}
