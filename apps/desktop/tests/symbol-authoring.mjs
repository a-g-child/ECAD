import { exposeDrawingPoints } from './drawing-pointer.mjs';
import { choosePlacementSymbol, openSymbolEditor } from './symbol-fixture.mjs';
/** Real retained pointer placement and independent project-owned symbol definition editing. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { resolve } from 'node:path';
export function registerSymbolAuthoring({ page, until, project, replaceProject, root, baseline }) {
  const snapshot = (p) =>
    p.evaluate(
      async () =>
        (
          await (
            await fetch('/bridge', {
              method: 'POST',
              headers: { 'Content-Type': 'application/json' },
              body: JSON.stringify({ type: 'snapshot' }),
            })
          ).json()
        ).ok.snapshot,
    );
  const world = (p, x, y, selector = '.canvas:not([hidden]) svg.drawing') =>
    p.locator(selector).evaluate(
      (svg, [x, y]) => {
        const q = new DOMPoint(x, y).matrixTransform(svg.getScreenCTM());
        return { x: q.x, y: q.y };
      },
      [x, y],
    );
  const symbols = (s) => s.scene.filter((r) => r.shape === 'symbol');
  test('symbol pointer placement drains delayed final clicks, snaps and cancels without creating equipment', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    await replaceProject(structuredClone(baseline()));
    const p = await page({ electrical: false });
    const before = await snapshot(p);
    await p.getByRole('tab', { name: 'Drawing', exact: true }).click();
    await p.getByRole('button', { name: 'Place symbol', exact: true }).click();
    await choosePlacementSymbol(p, undefined, { direct: true });
    assert.equal(await p.locator('dialog[open]').count(), 0);
    const designation = p.locator('input.symbol-designation-input:visible');
    await designation.waitFor();
    assert.equal(await p.locator('.symbol-bar input:visible').count(), 3);
    assert.equal(await p.locator('.symbol-bar .placement-guidance').count(), 0);
    await designation.fill('-POINTER-UI1');
    await p.getByRole('textbox', { name: 'Symbol X (µm)', exact: true }).waitFor();
    assert.deepEqual((await snapshot(p)).revision, before.revision);
    let delayed = false;
    await p.route('**/bridge', async (route) => {
      const r = route.request().postDataJSON();
      if (r?.type === 'preview_symbol' && !r.placement.exact && !delayed) {
        delayed = true;
        await new Promise((r) => setTimeout(r, 300));
      }
      await route.continue();
    });
    await exposeDrawingPoints(p, [
      [30, 20],
      [65, 40],
    ]);
    const hover = await world(p, 30, 20),
      click = await world(p, 65, 40);
    await p.mouse.move(hover.x, hover.y);
    await p.mouse.click(click.x, click.y);
    await until(async () => symbols(await snapshot(p)).some((r) => r.label === '-POINTER-UI1'));
    const placed = symbols(await snapshot(p)).find((r) => r.label === '-POINTER-UI1');
    assert.deepEqual(placed.points, [[65, 40]]);
    assert.equal(delayed, true);
    await p.unroute('**/bridge');
    await until(async () => (await designation.inputValue()) === '-POINTER-UI2');
    await p.mouse.click(hover.x, hover.y);
    await until(async () => symbols(await snapshot(p)).some((r) => r.label === '-POINTER-UI2'));
    await until(async () => (await designation.inputValue()) === '-POINTER-UI3');
    await p.keyboard.press('Escape');
    await designation.waitFor({ state: 'hidden' });
    await p.locator('.quick-access [data-action="document.undo"]').click();
    await until(async () => symbols(await snapshot(p)).length === symbols(before).length + 1);
    await p.locator('.quick-access [data-action="document.undo"]').click();
    await until(async () => symbols(await snapshot(p)).length === symbols(before).length);
    const undo = await snapshot(p);
    await p.getByRole('button', { name: 'Place symbol', exact: true }).click();
    await choosePlacementSymbol(p, undefined, { direct: true });
    await p.getByRole('textbox', { name: 'Symbol X (µm)', exact: true }).waitFor();
    await exposeDrawingPoints(p, [[62, 42]]);
    const hover2 = await world(p, 62, 42);
    await p.mouse.move(hover2.x, hover2.y);
    await p.keyboard.press('Escape');
    await until(
      async () =>
        !(await p.getByRole('textbox', { name: 'Symbol X (µm)', exact: true }).isVisible()),
    );
    assert.deepEqual((await snapshot(p)).revision, undo.revision);
    await p.locator('.quick-access [data-action="document.redo"]').click();
    await until(async () => symbols(await snapshot(p)).some((r) => r.label === '-POINTER-UI1'));
    assert.deepEqual(p.errors, []);
    await p.close();
    await replaceProject(original);
  });
  test('custom symbol tab edits pins and shared primitives, preserves draft history, publishes and places exact saved bodies', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    await replaceProject(structuredClone(baseline()));
    const p = await page({ electrical: false });
    const before = await snapshot(p);
    await p.getByRole('tab', { name: 'Library', exact: true }).click();
    await openSymbolEditor(p);
    await p.getByRole('tabpanel', { name: 'Symbol definition', exact: true }).waitFor();
    await p.getByRole('textbox', { name: 'Symbol name', exact: true }).fill('Custom UI body');
    await p.getByRole('textbox', { name: 'Symbol name', exact: true }).press('ControlOrMeta+Enter');
    await until(async () => (await snapshot(p)).symbol_editor?.name === 'Custom UI body');
    await p
      .getByRole('complementary', { name: 'Symbol paths and pins', exact: true })
      .getByRole('button', { name: 'Pin 1', exact: true })
      .click();
    await p.getByRole('textbox', { name: 'Pin X (µm)', exact: true }).fill('-9000');
    await p.getByRole('textbox', { name: 'Pin Y (µm)', exact: true }).fill('8000');
    await p.getByRole('textbox', { name: 'Pin Y (µm)', exact: true }).press('Enter');
    await until(async () =>
      (await snapshot(p)).symbol_editor?.pins.some(
        (v) => v.label === '1' && v.position[0] === '-9000' && v.position[1] === '8000',
      ),
    );
    const changed = await snapshot(p);
    assert.deepEqual(changed.revision, before.revision);
    assert.deepEqual(changed.scene, before.scene);
    await p.locator('.quick-access [data-action="document.undo"]').click();
    await until(async () =>
      (await snapshot(p)).symbol_editor.pins.some(
        (v) => v.label === '1' && v.position[0] === '-5000',
      ),
    );
    await p.locator('.quick-access [data-action="document.redo"]').click();
    await until(async () =>
      (await snapshot(p)).symbol_editor.pins.some(
        (v) => v.label === '1' && v.position[0] === '-9000' && v.position[1] === '8000',
      ),
    );
    await p.getByRole('button', { name: 'Draw symbol rectangle', exact: true }).click();
    await p.locator('#symbol-editor-panel[data-tool="rectangle"]').waitFor();
    const from = await world(p, 0, 15, '#symbol-editor-panel svg.symbol-preview'),
      to = await world(p, 20, 25, '#symbol-editor-panel svg.symbol-preview');
    await p.mouse.move(from.x, from.y);
    await p.mouse.down();
    await p.mouse.move(to.x, to.y, { steps: 4 });
    await p.mouse.up();
    try {
      await until(async () => (await snapshot(p)).symbol_editor.strokes.length === 4);
    } catch (error) {
      await p.screenshot({ path: resolve(root, 'target/ui/custom-symbol-failure.png') });
      throw new Error(
        `${error.message}: ${await p.locator('.status-message').innerText()} | ${JSON.stringify(p.errors)}`,
      );
    }
    await p
      .getByRole('button', { name: 'Save symbol revision to project', exact: true })
      .last()
      .click();
    await until(async () => (await snapshot(p)).symbol_editor.dirty === false);
    const savedBody = (await snapshot(p)).symbol_editor.published;
    await p.screenshot({ path: resolve(root, 'target/ui/custom-symbol-editor.png') });
    await p.getByRole('tab', { name: /DEMO · Conveyor/ }).click();
    await until(async () => !(await snapshot(p)).symbol_editor);
    await p.getByRole('tab', { name: 'Drawing', exact: true }).click();
    await p.getByRole('button', { name: 'Place symbol', exact: true }).click();
    await choosePlacementSymbol(p, savedBody);
    const dialog = p.getByRole('dialog', { name: 'Place symbol', exact: true });
    assert.equal(
      await dialog.locator('.symbol-body-preview').getAttribute('data-symbol'),
      savedBody,
    );
    assert.equal(await dialog.locator('.symbol-body-preview .symbol-stroke').count(), 4);
    await dialog.getByRole('textbox', { name: 'Designation', exact: true }).fill('-CUSTOM-UI');
    await dialog.getByRole('button', { name: 'Place device', exact: true }).click();
    await dialog.waitFor({ state: 'hidden' });
    await until(async () => symbols(await snapshot(p)).some((r) => r.label === '-CUSTOM-UI'));
    assert.equal(
      symbols(await snapshot(p)).find((r) => r.label === '-CUSTOM-UI').symbol.strokes.length,
      4,
    );
    await p.locator('.quick-access [data-action="document.save"]').click();
    await until(async () => !(await snapshot(p)).dirty);
    const saved = JSON.parse(await readFile(project(), 'utf8'));
    assert.equal(saved.schema_version, 18);
    assert.deepEqual(p.errors, []);
    await p.close();
    await replaceProject(saved);
    const reopened = await page({ electrical: false });
    assert.equal(
      symbols(await snapshot(reopened)).find((r) => r.label === '-CUSTOM-UI').symbol.strokes.length,
      4,
    );
    assert.deepEqual(reopened.errors, []);
    await reopened.close();
    await replaceProject(original);
  });
  test('variable-pin symbols add/remove pins and review complete swapped mappings for existing equipment', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    await replaceProject(structuredClone(baseline()));
    const p = await page({ electrical: false });
    const before = await snapshot(p);
    await p.getByRole('tab', { name: 'Library', exact: true }).click();
    await openSymbolEditor(p);
    await p.getByRole('tabpanel', { name: 'Symbol definition', exact: true }).waitFor();
    await p.getByRole('textbox', { name: 'Symbol name', exact: true }).fill('Three-pin UI');
    await p.getByRole('textbox', { name: 'Symbol name', exact: true }).press('ControlOrMeta+Enter');
    await until(async () => (await snapshot(p)).symbol_editor.name === 'Three-pin UI');
    await p.getByRole('button', { name: 'Add symbol pin', exact: true }).click();
    await until(async () => (await snapshot(p)).symbol_editor.pins.length === 3);
    await p.getByRole('textbox', { name: 'Pin label', exact: true }).fill('SHIELD');
    await p.getByRole('textbox', { name: 'Pin label', exact: true }).press('ControlOrMeta+Enter');
    await until(async () =>
      (await snapshot(p)).symbol_editor.pins.some((pin) => pin.label === 'SHIELD'),
    );
    await p.getByRole('button', { name: 'Add symbol pin', exact: true }).click();
    await until(async () => (await snapshot(p)).symbol_editor.pins.length === 4);
    await p.getByRole('button', { name: 'Remove symbol pin', exact: true }).click();
    await until(async () => (await snapshot(p)).symbol_editor.pins.length === 3);
    await p.locator('.quick-access [data-action="document.undo"]').click();
    await until(async () => (await snapshot(p)).symbol_editor.pins.length === 4);
    await p.locator('.quick-access [data-action="document.redo"]').click();
    await until(async () => (await snapshot(p)).symbol_editor.pins.length === 3);
    await p
      .getByRole('button', { name: 'Save symbol revision to project', exact: true })
      .last()
      .click();
    await until(async () => (await snapshot(p)).symbol_editor.dirty === false);
    const source = (await snapshot(p)).symbol_editor.published;
    await p.screenshot({ path: resolve(root, 'target/ui/variable-pin-symbol.png') });
    await p.getByRole('tab', { name: /DEMO · Conveyor/ }).click();
    await until(async () => !(await snapshot(p)).symbol_editor);
    await p.getByRole('tab', { name: 'Drawing', exact: true }).click();
    await p.getByRole('button', { name: 'Place symbol', exact: true }).click();
    await choosePlacementSymbol(p, source);
    let dialog = p.getByRole('dialog', { name: 'Place symbol', exact: true });
    await dialog.getByRole('textbox', { name: 'Designation', exact: true }).fill('-THREE');
    await dialog.getByRole('textbox', { name: 'Terminal for pin 1', exact: true }).fill('A');
    await dialog.getByRole('textbox', { name: 'Terminal for pin 2', exact: true }).fill('B');
    await dialog.getByRole('textbox', { name: 'Terminal for pin SHIELD', exact: true }).fill('PE');
    await dialog.getByRole('button', { name: 'Place device', exact: true }).click();
    await dialog.waitFor({ state: 'hidden' });
    await until(async () => symbols(await snapshot(p)).some((s) => s.label === '-THREE'));
    const created = await snapshot(p);
    const equipment = created.objects.find(
      (r) => r.target.kind === 'device' && r.label === '-THREE',
    );
    assert.equal(
      created.objects.filter(
        (r) => r.target.kind === 'terminal' && r.parent?.id === equipment.target.id,
      ).length,
      3,
    );
    const first = symbols(created).find((r) => r.label === '-THREE');
    await p.locator(`.canvas [data-object="symbol:${first.target.id}"] .symbol-bounds`).click();
    await p
      .getByRole('button', { name: 'Place existing device representation', exact: true })
      .click();
    dialog = p.getByRole('dialog', { name: 'Place existing device representation', exact: true });
    assert.equal(
      await dialog.getByRole('combobox', { name: 'Symbol body', exact: true }).inputValue(),
      source,
    );
    assert.equal(
      await dialog.getByRole('combobox', { name: 'Device', exact: true }).inputValue(),
      equipment.target.id,
    );
    await dialog.getByRole('combobox', { name: 'Symbol body', exact: true }).selectOption(source);
    await dialog
      .getByRole('combobox', { name: 'Device', exact: true })
      .selectOption(equipment.target.id);
    await dialog
      .getByRole('combobox', { name: 'Terminal for pin 1', exact: true })
      .selectOption({ label: 'Terminal PE' });
    await dialog
      .getByRole('combobox', { name: 'Terminal for pin SHIELD', exact: true })
      .selectOption({ label: 'Terminal A' });
    await dialog.getByRole('textbox', { name: 'Origin X', exact: true }).fill('80 mm');
    await dialog.getByRole('textbox', { name: 'Origin Y', exact: true }).fill('20 mm');
    await dialog
      .getByRole('combobox', { name: 'Terminal for pin 2', exact: true })
      .selectOption({ label: 'Terminal PE' });
    assert.equal(
      await dialog.getByRole('button', { name: 'Place representation', exact: true }).isDisabled(),
      true,
    );
    await dialog
      .getByRole('combobox', { name: 'Terminal for pin 2', exact: true })
      .selectOption({ label: 'Terminal B' });
    await dialog.screenshot({ path: resolve(root, 'target/ui/symbol-pin-mapping.png') });
    await dialog.getByRole('button', { name: 'Place representation', exact: true }).click();
    await dialog.waitFor({ state: 'hidden' });
    await until(
      async () => symbols(await snapshot(p)).filter((s) => s.label === '-THREE').length === 2,
    );
    const after = await snapshot(p);
    assert.equal(
      after.objects.filter((r) => r.target.kind === 'device').length,
      before.objects.filter((r) => r.target.kind === 'device').length + 1,
    );
    assert.equal(
      after.scene.some(
        (r) => r.shape === 'anchor' && JSON.stringify(r.points) === '[[75,25]]' && r.label === 'PE',
      ),
      true,
    );
    await p.locator('.quick-access [data-action="document.save"]').click();
    await until(async () => !(await snapshot(p)).dirty);
    const saved = JSON.parse(await readFile(project(), 'utf8'));
    assert.deepEqual(p.errors, []);
    await p.close();
    await replaceProject(saved);
    const reopened = await page({ electrical: false });
    assert.equal(symbols(await snapshot(reopened)).filter((s) => s.label === '-THREE').length, 2);
    assert.deepEqual(reopened.errors, []);
    await reopened.close();
    await replaceProject(original);
  });
}
