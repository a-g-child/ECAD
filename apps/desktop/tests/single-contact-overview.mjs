/** Exercise single-contact cable drawing, detailed assignment and conversion through the canvas. */
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { readFile } from 'node:fs/promises';
import { exposeDrawingPoints } from './drawing-pointer.mjs';
export function registerSingleContactOverview({ page, until, project, replaceProject, baseline }) {
  test('Single-contact overview cable supports XLR assignment, group drag, copy and paste, and context conversion', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    await replaceProject(structuredClone(baseline()));
    const p = await page({ electrical: false });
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
    const screenPoint = (point) =>
      p.locator('svg.drawing').evaluate((svg, point) => {
        const q = new DOMPoint(...point).matrixTransform(svg.getScreenCTM());
        return [q.x, q.y];
      }, point);
    const click = async (point, button = 'left') => {
      await p.mouse.click(...(await screenPoint(point)), { button });
    };
    const menu = p.getByRole('dialog', { name: 'Drawing object actions', exact: true });
    try {
      await p.getByRole('tab', { name: 'Drawing', exact: true }).click();
      for (const [designation, pins, x, y] of [
        ['X1', 3, 30, 55],
        ['X2', 3, 90, 55],
        ['X3', 1, 30, 25],
        ['X4', 1, 90, 25],
      ]) {
        await p.getByRole('button', { name: 'Place symbol', exact: true }).click();
        const library = p.getByRole('dialog', { name: 'Symbol library', exact: true });
        await library.getByRole('button', { name: 'List view', exact: true }).click();
        await library
          .locator('[data-result-key^="builtin:"]')
          .filter({ hasText: `Generic ${pins}-pin connector` })
          .first()
          .click();
        await library.getByRole('button', { name: 'Place with options…', exact: true }).click();
        const dialog = p.getByRole('dialog', { name: 'Place symbol', exact: true });
        for (const [name, value] of [
          ['Designation', designation],
          ['Origin X', x + ' mm'],
          ['Origin Y', y + ' mm'],
        ])
          await dialog.getByLabel(name, { exact: true }).fill(value);
        await dialog.getByRole('button', { name: 'Place device', exact: true }).click();
        await dialog.waitFor({ state: 'hidden' });
      }
      const symbols = async () => (await snapshot()).scene.filter((row) => row.symbol);
      const placed = await symbols();
      const source = placed.find((row) => row.label === 'X3');
      await exposeDrawingPoints(p, [
        [37, 32],
        [12, 18],
      ]);
      const bounds = p.locator(`.canvas [data-object="symbol:${source.target.id}"] .symbol-bounds`);
      const box = await bounds.boundingBox();
      await bounds.click({
        button: 'right',
        position: { x: box.width * 0.85, y: box.height * 0.85 },
      });
      await p
        .getByRole('dialog', { name: 'Symbol menu' })
        .getByRole('button', { name: 'Copy', exact: true })
        .click();
      await until(
        async () => (await p.locator('.status-message').innerText()) === 'Selection copied',
      );
      await click([12, 18], 'right');
      await p
        .getByRole('dialog', { name: 'Drawing canvas actions' })
        .getByRole('button', { name: 'Paste', exact: true })
        .click();
      await until(async () => (await symbols()).length === placed.length + 1);
      await p.locator('.canvas').focus();
      await p.keyboard.press('ControlOrMeta+z');
      await until(async () => (await symbols()).length === placed.length);
      await p.getByRole('button', { name: 'Draw cable', exact: true }).click();
      await p.locator('svg[data-wire-tool]').waitFor();
      const pins = [
        [25, 30],
        [85, 30],
      ];
      await exposeDrawingPoints(p, pins);
      for (const point of pins) await click(point);
      await p.locator('svg[data-wire-tool]').waitFor({ state: 'detached' });
      const s = await snapshot();
      assert.ok(s.scene.some((r) => r.cable_symbols));
      for (const [overview, detail, x] of [
        ['X3', 'X1', 37],
        ['X4', 'X2', 97],
      ]) {
        const source = s.scene.find((r) => r.symbol && r.label === overview);
        const dest = s.scene.find((r) => r.symbol && r.label === detail);
        await exposeDrawingPoints(p, [[x, 32]]);
        const bounds = p.locator(
          `.canvas [data-object="symbol:${source.target.id}"] .symbol-bounds`,
        );
        const box = await bounds.boundingBox();
        await bounds.click({
          button: 'right',
          position: { x: box.width * 0.85, y: box.height * 0.85 },
        });
        await p
          .getByRole('dialog', { name: 'Symbol menu', exact: true })
          .getByRole('button', { name: 'Connectors and cable attachments…', exact: true })
          .click();
        const dialog = p.getByRole('dialog', {
          name: 'Connectors and cable attachments',
          exact: true,
        });
        assert.equal(
          await dialog.getByLabel('Overview symbol', { exact: true }).inputValue(),
          source.target.id,
        );
        await dialog
          .getByLabel('Detailed connector', { exact: true })
          .selectOption(dest.symbol.device);
        await dialog.getByRole('button', { name: 'Apply', exact: true }).click();
        await dialog.waitFor({ state: 'hidden' });
        const caption = p.locator(
          `.canvas [data-object="object_label:symbol:${source.target.id}"]`,
        );
        await until(async () => (await caption.textContent())?.includes(detail));
      }
      // Window-select the drawn assembly, including its pin and designation labels.
      const drag = async (from, to) => {
        await p.mouse.move(...(await screenPoint(from)));
        await p.mouse.down();
        await p.mouse.move(...(await screenPoint(to)), { steps: 5 });
        await p.mouse.up();
      };
      const beforeDrag = (await snapshot()).scene;
      await exposeDrawingPoints(p, [
        [12, 18],
        [116, 45],
      ]);
      await drag([12, 18], [116, 45]);
      const selected = await p
        .locator('svg.drawing [data-object].selected')
        .evaluateAll((nodes) => nodes.map((n) => n.dataset.object));
      assert.ok(
        selected.some((id) => id.startsWith('cable:')),
        JSON.stringify(selected),
      );
      assert.equal(selected.filter((id) => id.startsWith('symbol:')).length, 2);
      await drag([53, 30], [58, 35]);
      const cablePoints = (scene) => scene.find((row) => row.cable_symbols).points;
      await until(
        async () =>
          JSON.stringify(cablePoints((await snapshot()).scene)) !==
          JSON.stringify(cablePoints(beforeDrag)),
      );
      const afterDrag = (await snapshot()).scene;
      const [oldEnd] = cablePoints(beforeDrag),
        [newEnd] = cablePoints(afterDrag);
      const dx = newEnd[0] - oldEnd[0],
        dy = newEnd[1] - oldEnd[1];
      const ids = s.scene
        .filter((row) => row.symbol && ['X3', 'X4'].includes(row.label))
        .map((row) => row.target.id);
      const movedSymbols = beforeDrag.filter((row) => row.symbol && ids.includes(row.target.id));
      assert.equal(movedSymbols.length, 2);
      for (const row of [...movedSymbols, beforeDrag.find((r) => r.cable_symbols)]) {
        const moved = afterDrag.find(
          (r) => r.target.kind === row.target.kind && r.target.id === row.target.id,
        );
        assert.deepEqual(
          moved.points,
          row.points.map(([x, y]) => [x + dx, y + dy]),
        );
      }
      await p.keyboard.press('ControlOrMeta+z');
      await until(
        async () => JSON.stringify((await snapshot()).scene) === JSON.stringify(beforeDrag),
      );
      await click([12, 18]);
      await click([53, 30], 'right');
      await menu.getByRole('button', { name: 'Convert cable to wire', exact: true }).click();
      await until(async () => !(await snapshot()).scene.some((r) => r.cable_symbols));
      await click([53, 30], 'right');
      await menu.getByRole('button', { name: 'Convert wire to cable', exact: true }).click();
      await until(async () => (await snapshot()).scene.some((r) => r.cable_symbols));
      await exposeDrawingPoints(p, [
        [12, 18],
        [116, 45],
      ]);
      await drag([12, 18], [116, 45]);
      const beforeCopy = (await snapshot()).scene;
      // Copy the selected overview assembly and paste it twice without renumbering the originals.
      const copyCount = beforeCopy.filter((r) => r.cable_symbols).length;
      await p.locator('.canvas').focus();
      await p.keyboard.press('ControlOrMeta+c');
      await until(
        async () => (await p.locator('.status-message').innerText()) === 'Selection copied',
      );
      await click([12, 18]);
      await until(
        async () =>
          !(await p.getByRole('button', { name: 'Save project', exact: true }).isDisabled()),
      );
      await click([12, 18], 'right');
      const background = p.getByRole('dialog', { name: 'Drawing canvas actions', exact: true });
      assert.ok(await background.getByRole('button', { name: 'Copy', exact: true }).isDisabled());
      assert.equal(await background.getByRole('button', { name: 'Paste sheet' }).count(), 0);
      await background.getByRole('button', { name: 'Paste', exact: true }).click();
      await until(
        async () =>
          (await snapshot()).scene.filter((r) => r.cable_symbols).length === copyCount + 1,
      );
      const firstCopy = (await snapshot()).scene.find(
        (r) =>
          r.cable_symbols &&
          !beforeCopy.some((old) => old.target.kind === 'cable' && old.target.id === r.target.id),
      );
      assert.ok(firstCopy);
      const [copyA, copyB] = firstCopy.points;
      await click([copyA[0] * 0.6 + copyB[0] * 0.4, copyA[1]], 'right');
      await p
        .getByRole('dialog', { name: 'Drawing selection actions', exact: true })
        .getByRole('button', { name: 'Paste', exact: true })
        .click();
      await until(
        async () =>
          (await snapshot()).scene.filter((r) => r.cable_symbols).length === copyCount + 2,
      );
      const names = (await snapshot()).scene.filter((r) => r.cable_symbols).map((r) => r.label);
      assert.equal(new Set(names).size, names.length);
      for (const count of [copyCount + 1, copyCount]) {
        await p.keyboard.press('ControlOrMeta+z');
        await until(
          async () => (await snapshot()).scene.filter((r) => r.cable_symbols).length === count,
        );
      }
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
}
