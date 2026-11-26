import { choosePlacementSymbol } from './symbol-fixture.mjs';
import { assertDialogPresentation } from './dialog-presentation.mjs';
/** Real placement, live labels, shared inspector, movement and saved symbol bodies. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { resolve } from 'node:path';
export function registerSymbolPlacement({
  page,
  until,
  project,
  replaceProject,
  pressAction,
  root,
  baseline,
}) {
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
  const symbols = (s) => s.scene.filter((r) => r.target.kind === 'symbol');
  const open = async (p, existing = false) => {
    await p.getByRole('tab', { name: 'Drawing', exact: true }).click();
    await p
      .getByRole('button', {
        name: existing ? 'Place existing device representation' : 'Place symbol',
        exact: true,
      })
      .click();
    if (!existing) await choosePlacementSymbol(p);
    const dialog = p.getByRole('dialog', {
      name: existing ? 'Place existing device representation' : 'Place symbol',
      exact: true,
    });
    await dialog.waitFor();
    return dialog;
  };
  test('place device and repeat representation share live designation, text options and saved equipment', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    await replaceProject(structuredClone(baseline()));
    const p = await page({ electrical: false });
    const before = await snapshot(p);
    let dialog = await open(p);
    await p.setViewportSize({ width: 960, height: 640 });
    await assertDialogPresentation(p, dialog, 'Place with pointer', '.metadata-fields');
    assert.equal(
      await dialog
        .getByRole('button', { name: 'Place with pointer', exact: true })
        .evaluate((n) => n.form !== null && n.type === 'submit'),
      true,
    );
    await p.screenshot({ path: resolve(root, 'target/ui/symbol-placement-dialog.png') });
    await p.setViewportSize({ width: 1360, height: 880 });
    await dialog.getByRole('button', { name: 'Cancel', exact: true }).click();
    assert.deepEqual((await snapshot(p)).revision, before.revision);
    dialog = await open(p);
    await dialog.getByRole('textbox', { name: 'Designation', exact: true }).fill('-UI1');
    await dialog.getByRole('textbox', { name: 'Origin X', exact: true }).fill('20 mm');
    await dialog.getByRole('textbox', { name: 'Origin Y', exact: true }).fill('20 mm');
    await dialog.getByRole('button', { name: 'Place device', exact: true }).click();
    await dialog.waitFor({ state: 'hidden' });
    await until(async () => symbols(await snapshot(p)).length === 1);
    let s = await snapshot(p);
    const symbol = symbols(s)[0];
    assert.deepEqual(symbol.points, [[20, 20]]);
    assert.equal(
      await p.locator(`[data-object="symbol:${symbol.target.id}"] .symbol-stroke`).count(),
      3,
    );
    const beforeDuplicate = await snapshot(p);
    dialog = await open(p);
    await dialog.getByRole('textbox', { name: 'Designation', exact: true }).fill('-UI1');
    await dialog.getByRole('button', { name: 'Place device', exact: true }).click();
    await until(async () =>
      (await dialog.getByRole('alert').innerText()).includes('already exists'),
    );
    assert.deepEqual((await snapshot(p)).revision, beforeDuplicate.revision);
    await dialog.getByRole('button', { name: 'Cancel', exact: true }).click();
    dialog = await open(p, true);
    await dialog
      .getByRole('combobox', { name: 'Device', exact: true })
      .selectOption({ label: '-UI1' });
    await dialog.getByRole('textbox', { name: 'Origin X', exact: true }).fill('80 mm');
    await dialog.getByRole('textbox', { name: 'Origin Y', exact: true }).fill('20 mm');
    await dialog.getByRole('button', { name: 'Place representation', exact: true }).click();
    await dialog.waitFor({ state: 'hidden' });
    await until(async () => symbols(await snapshot(p)).length === 2);
    await p.locator(`.canvas [data-object="symbol:${symbol.target.id}"] .symbol-bounds`).click();
    const designation = p.getByRole('textbox', { name: 'Designation', exact: true });
    await designation.fill('-LIVE');
    await designation.press('ControlOrMeta+Enter');
    await until(async () => symbols(await snapshot(p)).every((r) => r.label === '-LIVE'));
    assert.equal(await p.locator('.symbol-designation').filter({ hasText: '-LIVE' }).count(), 2);
    await p.locator('.canvas').focus();
    await p.keyboard.press('m');
    await p.getByRole('textbox', { name: /^Move X/ }).fill('40 mm');
    await p.getByRole('textbox', { name: /^Move Y/ }).fill('30 mm');
    await until(
      async () =>
        !(await p
          .locator('.move-bar')
          .getByRole('button', { name: 'Apply', exact: true })
          .isDisabled()),
    );
    await p.locator('.move-bar').getByRole('button', { name: 'Apply', exact: true }).click();
    await until(
      async () =>
        JSON.stringify(
          symbols(await snapshot(p)).find((r) => r.target.id === symbol.target.id).points,
        ) === '[[40,30]]',
    );
    await pressAction(p, 'Undo');
    assert.deepEqual(
      symbols(await snapshot(p)).find((r) => r.target.id === symbol.target.id).points,
      [[20, 20]],
    );
    await pressAction(p, 'Redo');
    assert.deepEqual(
      symbols(await snapshot(p)).find((r) => r.target.id === symbol.target.id).points,
      [[40, 30]],
    );
    const body = p.locator(`.canvas [data-object="symbol:${symbol.target.id}"] .symbol-bounds`);
    const box = await body.boundingBox();
    await p.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
    await p.mouse.down();
    await p.mouse.move(box.x + box.width / 2 + 46, box.y + box.height / 2 - 20, { steps: 6 });
    await p.mouse.up();
    await until(
      async () =>
        JSON.stringify(
          symbols(await snapshot(p)).find((r) => r.target.id === symbol.target.id).points,
        ) !== '[[40,30]]',
    );
    const dragged = symbols(await snapshot(p)).find((r) => r.target.id === symbol.target.id).points;
    await pressAction(p, 'Undo');
    assert.deepEqual(
      symbols(await snapshot(p)).find((r) => r.target.id === symbol.target.id).points,
      [[40, 30]],
    );
    await pressAction(p, 'Redo');
    assert.deepEqual(
      symbols(await snapshot(p)).find((r) => r.target.id === symbol.target.id).points,
      dragged,
    );
    assert.equal(
      await p.getByRole('button', { name: 'Rotate selection · R', exact: true }).isDisabled(),
      true,
    );
    assert.equal(
      await p.getByRole('button', { name: 'Mirror selection', exact: true }).isDisabled(),
      true,
    );
    await p.getByRole('button', { name: 'Text bold', exact: true }).click();
    await until(
      async () =>
        symbols(await snapshot(p)).find((r) => r.target.id === symbol.target.id).text_format
          ?.bold === true,
    );
    await until(
      async () => !(await p.locator('.quick-access [data-action="document.save"]').isDisabled()),
    );
    await p.screenshot({ path: resolve(root, 'target/ui/symbol-placement.png') });
    await pressAction(p, 'Save project');
    const saved = JSON.parse(await readFile(project(), 'utf8'));
    assert.equal(saved.schema_version, 17);
    assert.equal(
      (await snapshot(p)).objects.filter((r) => r.target.kind === 'device').length,
      before.objects.filter((r) => r.target.kind === 'device').length + 1,
    );
    assert.deepEqual(p.errors, []);
    await p.close();
    await replaceProject(saved);
    const reopened = await page({ electrical: false });
    await until(async () => symbols(await snapshot(reopened)).length === 2);
    assert.equal(
      await reopened.locator('.symbol-designation').filter({ hasText: '-LIVE' }).count(),
      2,
    );
    assert.deepEqual(reopened.errors, []);
    await reopened.close();
    await replaceProject(original);
  });
}
