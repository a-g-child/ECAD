/** Independently dragged live captions use real Rust commands, exact history and guarded save. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { exposeDrawingPoints } from './drawing-pointer.mjs';
import { menuCommand } from './command-surface.mjs';
export function registerObjectLabels({ page, until, project, replaceProject, baseline }) {
  test('Object labels select and move independently while keeping live owners and exact saved history', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    await replaceProject(structuredClone(baseline()));
    let p = await page({ electrical: false });
    const snapshot = () =>
      p.evaluate(
        async () =>
          (
            await (
              await fetch('/bridge', {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: '{"type":"snapshot"}',
              })
            ).json()
          ).ok.snapshot,
      );
    const world = (point) =>
      p.locator('svg.drawing').evaluate((svg, point) => {
        const q = new DOMPoint(...point).matrixTransform(svg.getScreenCTM());
        return { x: q.x, y: q.y };
      }, point);
    const rows = async () => (await snapshot()).scene;
    const label = (owner) =>
      rows().then((rows) =>
        rows.find((r) => r.target.kind === 'object_label' && r.target.id === owner),
      );
    const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);
    try {
      for (const [n, x] of [
        [1, '120 mm'],
        [2, '180 mm'],
      ]) {
        await p.getByRole('tab', { name: 'Drawing', exact: true }).click();
        await p.getByRole('button', { name: 'Place symbol', exact: true }).click();
        const library = p.getByRole('dialog', { name: 'Symbol library', exact: true });
        await library.getByRole('button', { name: 'List view', exact: true }).click();
        await library
          .locator('[data-result-key^="builtin:"]')
          .filter({ hasText: 'Cable connector (2 contacts)' })
          .first()
          .click();
        await library.getByRole('button', { name: 'Place with options…', exact: true }).click();
        const dialog = p.getByRole('dialog', { name: 'Place symbol', exact: true });
        await dialog.waitFor();
        await dialog.getByLabel('Designation', { exact: true }).fill(`-LABEL${n}`);
        await dialog.getByLabel('Origin X', { exact: true }).fill(x);
        await dialog.getByLabel('Origin Y', { exact: true }).fill('110 mm');
        await dialog.getByRole('button', { name: 'Place device', exact: true }).click();
        await dialog.waitFor({ state: 'hidden' });
      }
      let s = await snapshot();
      const symbols = s.scene
        .filter((r) => r.symbol?.cable_attachment)
        .sort((a, b) => a.label.localeCompare(b.label));
      await exposeDrawingPoints(
        p,
        symbols.map((r) => r.points[0]),
      );
      const ports = await Promise.all(
        symbols.map(async (r) => {
          const q = await p
            .locator(`[data-object="symbol:${r.target.id}"] .cable-attachment`)
            .boundingBox();
          assert.ok(q);
          return [q.x + q.width / 2, q.y + q.height / 2];
        }),
      );
      await p.getByRole('tab', { name: 'Electrical', exact: true }).click();
      await p.getByRole('button', { name: 'Draw wire', exact: true }).click();
      await p.locator('svg.drawing[data-wire-tool="connect"]').waitFor();
      for (const q of ports) await p.mouse.click(...q);
      await p.locator('svg.drawing[data-wire-tool]').waitFor({ state: 'detached' });
      s = await snapshot();
      const cable = s.scene.find((r) => r.cable_symbols);
      const anchor = s.scene.find(
        (r) => r.target.kind === 'anchor' && !r.symbol_pin && r.shape === 'anchor',
      );
      assert.ok(anchor);
      const owners = [
        `symbol:${symbols[0].target.id}`,
        `anchor:${anchor.target.id}`,
        `cable:${cable.view}:${cable.target.id}`,
      ];
      const before = await snapshot();
      for (const owner of owners) {
        const row = await label(owner);
        assert.ok(row);
        await exposeDrawingPoints(p, [
          row.points[0],
          [row.points[0][0] + 10, row.points[0][1] + 10],
        ]);
        const glyph = p.locator(`[data-object="object_label:${owner}"] text.ink`);
        const box = await glyph.boundingBox();
        assert.ok(box);
        const a = await world(row.points[0]),
          b = await world([row.points[0][0] + 10, row.points[0][1] + 10]);
        await p.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
        await p.mouse.down();
        await p.mouse.move(box.x + box.width / 2 + b.x - a.x, box.y + box.height / 2 + b.y - a.y, {
          steps: 4,
        });
        await p.mouse.up();
        await until(async () => !same((await label(owner)).points, row.points));
        await until(
          async () =>
            (await p.locator(`[data-object="object_label:${owner}"].selected`).count()) === 1,
        );
        const after = await snapshot();
        assert.deepEqual(after.objects, before.objects);
        assert.deepEqual(
          after.scene.find(
            (r) => r.target.kind === owner.split(':')[0] && r.target.id === owner.split(':').at(-1),
          ).points,
          before.scene.find(
            (r) => r.target.kind === owner.split(':')[0] && r.target.id === owner.split(':').at(-1),
          ).points,
        );
        await until(
          async () =>
            await p.getByRole('button', { name: 'Save project', exact: true }).isEnabled(),
        );
      }
      const moved = await snapshot();
      await menuCommand(p, 'Edit', 'document.undo');
      await until(async () =>
        same(
          (await label(owners[2])).points,
          before.scene.find((r) => r.target.kind === 'object_label' && r.target.id === owners[2])
            .points,
        ),
      );
      await menuCommand(p, 'Edit', 'document.redo');
      await until(async () => same((await snapshot()).scene, moved.scene));
      // Cancellation changes neither the text placement nor its owner.
      const row = await label(owners[2]);
      await exposeDrawingPoints(p, [row.points[0], [row.points[0][0] + 10, row.points[0][1] + 10]]);
      const glyph = p.locator(`[data-object="object_label:${owners[2]}"] text.ink`),
        box = await glyph.boundingBox();
      assert.ok(box);
      await p.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
      await p.mouse.down();
      await p.mouse.move(box.x + box.width / 2 + 30, box.y + box.height / 2 + 20, { steps: 3 });
      await until(
        async () => (await p.locator('.move-preview[data-object^="object_label:"]').count()) > 0,
      );
      await p.keyboard.press('Escape');
      await p.mouse.up();
      await until(
        async () => await p.getByRole('button', { name: 'Save project', exact: true }).isEnabled(),
      );
      assert.deepEqual((await snapshot()).scene, moved.scene);
      await p.getByRole('button', { name: 'Save project', exact: true }).click();
      await until(async () => !(await snapshot()).dirty);
      assert.equal(JSON.parse(await readFile(project(), 'utf8')).schema_version, 40);
      assert.deepEqual(p.errors, []);
      await p.close();
      p = await page({ electrical: false });
      assert.deepEqual((await snapshot()).scene, moved.scene);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
}
