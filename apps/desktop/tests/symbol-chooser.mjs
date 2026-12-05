import { exposeDrawingPoints } from './drawing-pointer.mjs';
import { choosePlacementSymbol, openSymbolEditor } from './symbol-fixture.mjs';
/** Saved symbols are discoverable from Drawing and Library and place their exact reviewed body. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { resolve } from 'node:path';
export function registerSymbolChooser({ page, until, project, replaceProject, baseline, root }) {
  test('Place symbol previews saved bodies and places the chosen variable-pin symbol on the sheet', async () => {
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
    await p.getByRole('tab', { name: 'Library', exact: true }).click();
    await openSymbolEditor(p);
    await p
      .getByRole('textbox', { name: 'Symbol name', exact: true })
      .fill('Chooser custom symbol');
    await p.getByRole('textbox', { name: 'Symbol name', exact: true }).press('ControlOrMeta+Enter');
    await until(async () => (await snapshot()).symbol_editor.name === 'Chooser custom symbol');
    await p.getByRole('button', { name: 'Add symbol pin', exact: true }).click();
    await until(async () => (await snapshot()).symbol_editor.pins.length === 3);
    await p
      .getByRole('button', { name: 'Save symbol revision to project', exact: true })
      .last()
      .click();
    await until(async () => (await snapshot()).symbol_editor.dirty === false);
    const body = (await snapshot()).symbol_editor;
    await p.getByRole('button', { name: 'Close symbol editor', exact: true }).click();
    await until(async () => !(await snapshot()).symbol_editor);
    const before = await snapshot();
    await p.getByRole('tab', { name: 'Drawing', exact: true }).click();
    await p.getByRole('button', { name: 'Place symbol', exact: true }).click();
    await choosePlacementSymbol(p, body.published);
    let dialog = p.getByRole('dialog', { name: 'Place symbol', exact: true });
    assert.equal(
      await dialog.locator('.symbol-body-preview').getAttribute('data-symbol'),
      body.published,
    );
    assert.equal(
      await dialog.locator('.symbol-body-preview').getAttribute('data-symbol'),
      body.published,
    );
    assert.equal(await dialog.locator('svg [data-pin]').count(), 3);
    assert.equal(await dialog.locator('svg .symbol-stroke').count(), body.strokes.length);
    assert.deepEqual((await snapshot()).revision, before.revision);
    await dialog.getByRole('button', { name: 'Cancel', exact: true }).click();
    await p.getByRole('tab', { name: 'Drawing', exact: true }).click();
    await p.getByRole('button', { name: 'Place symbol', exact: true }).click();
    await choosePlacementSymbol(p, body.published);
    dialog = p.getByRole('dialog', { name: 'Place symbol', exact: true });
    const change = dialog.getByRole('button', { name: 'Change symbol', exact: true });
    const picker = p.getByRole('dialog', { name: 'Choose placement symbol' });
    const designation = dialog.getByLabel('Designation', { exact: true });
    const origin = dialog.getByLabel('Origin X', { exact: true });
    const pin = dialog.getByRole('textbox', { name: /^Terminal for pin / }).first();
    await designation.fill('-PICKED');
    await origin.fill('12 mm');
    await pin.fill('Edited pin');
    await change.click();
    const listBounds = await picker.getByLabel('Symbol revisions').boundingBox();
    const searchBounds = await picker.getByLabel('Search symbol library').boundingBox();
    assert.ok(listBounds.height > searchBounds.height * 2, 'Show several revisions at once');
    await picker.getByLabel('Search symbol library').fill('no such symbol');
    await picker.getByText('No matching symbols').waitFor();
    await picker.press('Escape');
    assert.equal(await designation.inputValue(), '-PICKED');
    assert.equal(await origin.inputValue(), '12 mm');
    assert.equal(await pin.inputValue(), 'Edited pin');
    for (const name of ['Generic two-pin device', 'Chooser custom symbol']) {
      await change.click();
      await picker.getByLabel('Search symbol library').fill(name);
      await picker
        .getByRole('option', { name: new RegExp(name) })
        .first()
        .waitFor({ state: 'attached' });
      await picker.getByRole('button', { name: 'Use symbol' }).click();
      await picker.waitFor({ state: 'hidden' });
      assert.equal(await designation.inputValue(), '-PICKED');
      assert.equal(await origin.inputValue(), '12 mm');
      assert.equal(
        await dialog.locator('svg [data-pin]').count(),
        name.startsWith('Generic') ? 2 : 3,
      );
    }
    assert.equal(await dialog.locator('svg [data-pin]').count(), 3);
    await dialog.getByRole('textbox', { name: 'Designation', exact: true }).fill('-PICKED');
    await dialog.screenshot({ path: resolve(root, 'target/ui/place-saved-symbol.png') });
    // Enter takes the reviewed body into pointer placement rather than placing at 0,0.
    await dialog.getByRole('textbox', { name: 'Designation', exact: true }).press('Enter');
    await p.getByRole('textbox', { name: 'Symbol X (µm)', exact: true }).waitFor();
    assert.deepEqual((await snapshot()).revision, before.revision);
    await exposeDrawingPoints(p, [[65, 30]]);
    const point = await p.locator('.canvas svg.drawing').evaluate((svg) => {
      const p = new DOMPoint(65, 30).matrixTransform(svg.getScreenCTM());
      return { x: p.x, y: p.y };
    });
    await p.mouse.click(point.x, point.y);
    await until(async () =>
      (await snapshot()).scene.some((r) => r.shape === 'symbol' && r.label === '-PICKED'),
    );
    const placed = (await snapshot()).scene.find(
      (r) => r.shape === 'symbol' && r.label === '-PICKED',
    );
    assert.equal(placed.symbol.source, body.published);
    assert.deepEqual(placed.points, [[65, 30]]);
    assert.equal(
      (await snapshot()).objects.filter(
        (r) => r.target.kind === 'terminal' && r.parent?.id === placed.symbol.device,
      ).length,
      3,
    );
    assert.deepEqual(p.errors, []);
    await p.close();
    await replaceProject(original);
  });
}
