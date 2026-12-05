import { activeSheetId, openProjectSheet, projectSheetIds } from './sheet-navigation.mjs';
import { menuCommand } from './command-surface.mjs';
import { clickCommand, commandControl } from './command-surface.mjs';
/** Template-backed sheet editing uses real Rust geometry, retained reviews and exact history. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { resolve } from 'node:path';
export function registerSheetTests({
  page,
  button,
  until,
  bounds,
  root,
  project,
  pressAction,
  replaceProject,
}) {
  const dialog = (p) => p.getByRole('dialog', { name: 'Sheets and paper', exact: true });
  const field = (p, name) => dialog(p).getByRole('textbox', { name, exact: true });
  const control = (p, name) => dialog(p).getByRole('button', { name, exact: true });
  async function open(p) {
    await p.getByRole('tab', { name: 'Drawing', exact: true }).click();
    await clickCommand(p, 'Sheets and paper');
    await dialog(p).waitFor();
    await until(async () => !(await control(p, 'Close').isDisabled()));
  }
  async function preview(p) {
    await until(async () => !(await control(p, 'Apply sheet').isDisabled()));
  }
  async function apply(p) {
    await control(p, 'Apply sheet').click();
    await dialog(p).waitFor({ state: 'hidden' });
    await p.waitForFunction(
      () =>
        document.querySelector('.status-message')?.textContent ===
        'Sheet layout updated · one undo operation',
    );
  }
  async function save(p) {
    await pressAction(p, 'Save project', 'Project saved');
  }
  test('sheet preview ignores a delayed valid reply after a newer invalid edit', async () => {
    const p = await page();
    let release;
    const held = new Promise((resolve) => {
      release = resolve;
    });
    try {
      await open(p);
      await preview(p);
      assert.equal(await control(p, 'Preview sheet').count(), 0);
      let started;
      const first = new Promise((resolve) => {
        started = resolve;
      });
      await p.route('**/bridge', async (route) => {
        const request = route.request().postDataJSON();
        if (request.type !== 'preview_sheet' || request.sheet.title !== 'Earlier title')
          return route.continue();
        const response = await route.fetch();
        started();
        await held;
        await route.fulfill({ response });
      });
      await field(p, 'Sheet title').fill('Earlier title');
      await first;
      await field(p, 'Sheet title').fill('');
      assert.equal(await control(p, 'Apply sheet').isDisabled(), true);
      release();
      await until(async () => !!(await dialog(p).getByRole('alert').innerText()));
      assert.equal(await control(p, 'Apply sheet').isDisabled(), true);
      await field(p, 'Sheet title').fill('Latest title');
      await preview(p);
      await control(p, 'Close').click();
      await dialog(p).waitFor({ state: 'hidden' });
    } finally {
      release();
      await p.close();
    }
  });
  test('sheet paper and placement preview preserve geometry and open as an editable sheet', async () => {
    const p = await page();
    await save(p);
    const original = JSON.parse(await readFile(project(), 'utf8')),
      before = await bounds(p),
      modelBox = await p.locator('svg.drawing').getAttribute('viewBox');
    await open(p);
    await control(p, 'New sheet').click();
    await until(async () => !(await field(p, 'Sheet title').isDisabled()));
    await field(p, 'Drawing number').fill('DWG-001');
    await field(p, 'Sheet title').fill('Harness\nDetail');
    assert.equal(await field(p, 'Paper width (µm)').getAttribute('readonly'), '');
    assert.equal(await field(p, 'Left margin (µm)').getAttribute('readonly'), '');
    assert.equal(await dialog(p).getByRole('combobox', { name: 'Paper preset' }).count(), 0);
    await field(p, 'Scale denominator').fill('0');
    await until(async () => (await dialog(p).getByRole('alert').innerText()).includes('positive'));
    assert.equal(await control(p, 'Apply sheet').isDisabled(), true);
    assert.doesNotMatch(await p.title(), /^●/);
    const templates = dialog(p).getByRole('combobox', { name: 'Sheet template', exact: true });
    await templates.selectOption(
      await templates
        .getByRole('option', { name: /^A3 portrait saved layout/ })
        .first()
        .getAttribute('value'),
    );
    const selectedTemplate = await templates.inputValue();
    assert.equal(await field(p, 'Paper width (µm)').inputValue(), '297000');
    assert.equal(await field(p, 'Paper height (µm)').inputValue(), '420000');
    for (const [name, value] of [
      ['Scale denominator', '2'],
      ['Paper origin X (µm)', '30000'],
      ['Paper origin Y (µm)', '70000'],
      ['View origin X (µm)', '10000'],
      ['View origin Y (µm)', '-5000'],
    ])
      await field(p, name).fill(value);
    await preview(p);
    assert.equal(
      await dialog(p).locator('.sheet-placement').getAttribute('transform'),
      'translate(30 70) scale(0.5) translate(-10 5)',
    );
    assert.equal(await dialog(p).locator('.sheet-draft-preview polyline').count(), 2);
    assert.equal(
      await dialog(p).locator('.sheet-draft-preview .sheet-frame').getAttribute('data-template'),
      selectedTemplate,
    );
    assert.equal(await dialog(p).locator('.sheet-draft-preview .frame-cell').count(), 8);
    assert.equal(
      await dialog(p)
        .locator('[data-field="sheet.title"] text.frame-value')
        .getAttribute('aria-label'),
      'Harness\nDetail',
    );
    assert.equal(await dialog(p).locator('[data-field="sheet.title"] tspan').count(), 3);
    assert.equal(
      await dialog(p).locator('[data-field="document.sheet_count"] text.frame-value').textContent(),
      '2 / 2',
    );
    const frameBorder = await dialog(p)
      .locator('.sheet-draft-preview .frame-border')
      .getAttribute('width');
    assert.deepEqual(await bounds(p), before);
    await p.setViewportSize({ width: 960, height: 640 });
    const rect = await dialog(p).boundingBox(),
      applyBounds = await control(p, 'Apply sheet').boundingBox();
    assert.ok(
      rect.x >= 0 && rect.x + rect.width <= 960 && rect.y >= 0 && rect.y + rect.height <= 640,
    );
    assert.ok(applyBounds.y + applyBounds.height <= rect.y + rect.height);
    await p.screenshot({ path: resolve(root, 'target/ui/sheet-layout.png') });
    await apply(p);
    await p.setViewportSize({ width: 1360, height: 880 });
    await save(p);
    const saved = JSON.parse(await readFile(project(), 'utf8')),
      sheet = saved.sheets.find((s) => s.number === 'DWG-001');
    assert.equal(saved.schema_version, 13);
    assert.deepEqual(sheet.paper, {
      width_um: 297000,
      height_um: 420000,
      margins_um: [15000, 10000, 10000, 10000],
    });
    assert.deepEqual(sheet.placement.scale, [1, 2]);
    assert.deepEqual(sheet.placement.paper_origin_um, [30000, 70000]);
    assert.deepEqual(sheet.placement.view_origin_um, [10000, -5000]);
    saved.sheets = original.sheets;
    saved.drawing_documents = original.drawing_documents;
    assert.deepEqual(saved, original);
    await openProjectSheet(p, sheet.id);
    await until(async () => (await activeSheetId(p)) === sheet.id);
    await until(
      async () =>
        !(await p.locator('.quick-access button[data-action="document.save"]').isDisabled()),
    );
    await pressAction(p, 'Fit drawing · F');
    await p.getByRole('img', { name: 'Electrical drawing' }).waitFor();
    assert.equal(await p.getByRole('combobox', { name: 'Drawing view', exact: true }).count(), 0);
    assert.equal(await p.locator('.sheet-surface').count(), 0);
    assert.equal(await p.locator('svg.drawing .frame-border').getAttribute('width'), frameBorder);
    assert.equal(await p.locator('svg.drawing .frame-cell').count(), 8);
    assert.ok(saved.drawing_documents[0].default_template.saved);
    assert.match(await p.locator('.paper-badge').textContent(), /Shared drawing on 2 sheets/);
    assert.equal(await button(p, 'Create annotation · T').isDisabled(), false);
    await p.locator('.canvas').focus();
    await p.keyboard.press('t');
    await p.getByRole('textbox', { name: 'Annotation text', exact: true }).waitFor();
    assert.equal(
      await p.getByRole('combobox', { name: 'Open editors', exact: true }).isDisabled(),
      true,
    );
    const annotation = p.getByRole('textbox', { name: 'Annotation text', exact: true });
    await until(async () => await annotation.isEnabled());
    await annotation.press('Escape');
    await until(
      async () =>
        !(await p.getByRole('combobox', { name: 'Open editors', exact: true }).isDisabled()),
    );
    const paper = p.locator('svg.drawing'),
      box = await paper.getAttribute('viewBox'),
      area = await paper.boundingBox();
    await p.mouse.move(area.x + area.width / 2, area.y + area.height / 2);
    await p.mouse.wheel(0, -120);
    await until(async () => (await paper.getAttribute('viewBox')) !== box);
    await p.locator('.canvas').focus();
    await p.keyboard.press('f');
    await until(async () => (await paper.getAttribute('viewBox')) === box);
    await p.screenshot({ path: resolve(root, 'target/ui/editable-sheet.png') });
    await openProjectSheet(p, original.sheets[0].id);
    await until(async () => (await activeSheetId(p)) === original.sheets[0].id);
    await until(
      async () =>
        !(await p.locator('.quick-access button[data-action="document.save"]').isDisabled()),
    );
    assert.equal(await paper.getAttribute('viewBox'), modelBox);
    const label = 'label:00000000000000000000000000000001';
    await openProjectSheet(p, sheet.id);
    await until(async () => (await activeSheetId(p)) === sheet.id);
    await until(
      async () =>
        !(await p.locator('.quick-access button[data-action="document.save"]').isDisabled()),
    );
    await p.locator(`.tree-item[data-object="${label}"]`).click();
    await p.locator('[data-property="drawing_text"] textarea').fill('Shared drawing\nEdited');
    await p.locator('[data-property="drawing_text"] textarea').press('Control+Enter');
    await p.waitForFunction(
      () =>
        document.querySelector('.status-message')?.textContent ===
        'Property updated · one undo operation',
    );
    await openProjectSheet(p, original.sheets[0].id);
    await until(async () => (await activeSheetId(p)) === original.sheets[0].id);
    await until(
      async () =>
        !(await p.locator('.quick-access button[data-action="document.save"]').isDisabled()),
    );
    assert.equal(
      await p.locator(`svg.drawing [data-object="${label}"] text.ink`).getAttribute('aria-label'),
      'Shared drawing\nEdited',
    );
    await pressAction(p, 'Undo', 'Undo complete');
    await openProjectSheet(p, sheet.id);
    await until(async () => (await activeSheetId(p)) === sheet.id);
    await until(
      async () =>
        !(await p.locator('.quick-access button[data-action="document.save"]').isDisabled()),
    );
    assert.equal(
      await p.locator(`svg.drawing [data-object="${label}"] text.ink`).getAttribute('aria-label'),
      'CONVEYOR / SIGNAL HARNESS',
    );
    await openProjectSheet(p, original.sheets[0].id);
    await until(async () => (await activeSheetId(p)) === original.sheets[0].id);
    await until(
      async () =>
        !(await p.locator('.quick-access button[data-action="document.save"]').isDisabled()),
    );
    await pressAction(p, 'Undo', 'Undo complete');
    assert.equal((await projectSheetIds(p)).length, 1);
    await pressAction(p, 'Redo', 'Redo complete');
    assert.doesNotMatch(await p.title(), /^●/);
    assert.deepEqual(await bounds(p), before);
    assert.deepEqual(p.errors, []);
    await p.close();
  });
  test('blank sheets retain explicit drawing numbers across reorder/remove/undo and no-op preview preserves redo', async () => {
    const p = await page(),
      source = JSON.parse(await readFile(project(), 'utf8')).drawing;
    await open(p);
    await control(p, 'New sheet').click();
    await until(async () => !(await field(p, 'Sheet title').isDisabled()));
    await field(p, 'Sheet title').fill('Cover');
    await dialog(p).getByRole('combobox', { name: 'Placed drawing view' }).selectOption('');
    await preview(p);
    assert.equal(await dialog(p).locator('.sheet-placement').count(), 0);
    await apply(p);
    await save(p);
    let sheets = JSON.parse(await readFile(project(), 'utf8')).sheets;
    const cover = sheets.find((s) => s.title === 'Cover'),
      drawing = sheets.find((s) => s.number === 'DWG-001');
    assert.equal(cover.number, '1');
    await open(p);
    await dialog(p).getByRole('combobox', { name: 'Edit sheet' }).selectOption(cover.id);
    await control(p, 'Move up').click();
    await dialog(p).waitFor({ state: 'hidden' });
    await save(p);
    const reordered = JSON.parse(await readFile(project(), 'utf8'));
    sheets = reordered.drawing_documents.flatMap((d) =>
      d.sheets.map((id) => reordered.sheets.find((s) => s.id === id)),
    );
    assert.deepEqual(
      sheets.map((s) => s.number),
      ['DEMO', '1', 'DWG-001'],
    );
    await openProjectSheet(p, cover.id);
    await until(async () => (await activeSheetId(p)) === cover.id);
    await until(
      async () =>
        !(await p.locator('.quick-access button[data-action="document.save"]').isDisabled()),
    );
    assert.equal(await button(p, 'Fit drawing · F').isDisabled(), false);
    const coverBox = await p.locator('svg.drawing').getAttribute('viewBox');
    await p.locator('.canvas').hover();
    await p.mouse.wheel(0, -120);
    await until(async () => (await p.locator('svg.drawing').getAttribute('viewBox')) !== coverBox);
    await p.locator('.canvas').focus();
    await p.keyboard.press('f');
    await until(async () => (await p.locator('svg.drawing').getAttribute('viewBox')) === coverBox);
    await p.locator('svg.drawing').click({ button: 'right' });
    const sheetMenu = p.getByRole('dialog', { name: 'Drawing canvas actions', exact: true });
    for (const name of ['Copy', 'Paste', 'Move precisely…']) {
      assert.ok(await sheetMenu.getByRole('button', { name, exact: true }).isDisabled());
    }
    assert.equal(await sheetMenu.getByRole('button', { name: 'Paste sheet' }).count(), 0);
    assert.equal(await p.getByRole('dialog', { name: 'Sheets and paper' }).isVisible(), false);
    await sheetMenu.getByRole('button', { name: 'Sheet properties…' }).click();
    await dialog(p).waitFor();
    assert.equal(
      await dialog(p).getByRole('combobox', { name: 'Edit sheet' }).inputValue(),
      cover.id,
    );
    await control(p, 'Remove sheet').click();
    await dialog(p).waitFor({ state: 'hidden' });
    assert.equal(await activeSheetId(p), '00000000000000000000000000000001');
    await pressAction(p, 'Undo', 'Undo complete');
    assert.doesNotMatch(await p.title(), /^●/);
    await open(p);
    await preview(p);
    await control(p, 'Apply sheet').click();
    await dialog(p).waitFor({ state: 'hidden' });
    await p.waitForFunction(
      () =>
        document.querySelector('.status-message')?.textContent ===
        'Sheet layout already matches · no document changes',
    );
    assert.equal(await button(p, 'Redo').isDisabled(), false);
    await pressAction(p, 'Redo', 'Redo complete');
    await pressAction(p, 'Undo', 'Undo complete');
    for (const id of [cover.id, drawing.id]) {
      await open(p);
      await dialog(p).getByRole('combobox', { name: 'Edit sheet' }).selectOption(id);
      await control(p, 'Remove sheet').click();
      await dialog(p).waitFor({ state: 'hidden' });
    }
    await save(p);
    const final = JSON.parse(await readFile(project(), 'utf8'));
    assert.deepEqual(
      final.sheets.map((s) => s.number),
      ['DEMO'],
    );
    assert.deepEqual(final.drawing, source);
    assert.deepEqual(p.errors, []);
    await p.close();
  });
  test('frame fields refresh from project metadata with literal multiline overflow, undo and locked paper properties', async () => {
    const p = await page(),
      before = await bounds(p);
    await open(p);
    await control(p, 'New sheet').click();
    await until(async () => !(await field(p, 'Sheet title').isDisabled()));
    await field(p, 'Sheet title').fill('Frame check');
    await dialog(p).getByRole('combobox', { name: 'Placed drawing view' }).selectOption('');
    await preview(p);
    await apply(p);
    await menuCommand(p, 'File', 'document.metadata.edit');
    const info = p.getByRole('dialog', { name: 'Project properties', exact: true });
    await info
      .getByRole('textbox', { name: 'Company name', exact: true })
      .fill('ACME <literal>\nSecond line\nThird line');
    await info.getByRole('button', { name: 'Apply properties', exact: true }).click();
    await info.waitFor({ state: 'hidden' });
    await until(async () => (await projectSheetIds(p)).length === 2);
    const id = (await projectSheetIds(p))[1];
    await openProjectSheet(p, id);
    await until(async () => (await activeSheetId(p)) === id);
    await until(
      async () =>
        !(await p.locator('.quick-access button[data-action="document.save"]').isDisabled()),
    );
    const company = p.locator('svg.drawing [data-field="company.name"]');
    assert.equal(
      await company.locator('text.frame-value').getAttribute('aria-label'),
      'ACME <literal>\nSecond line\nThird line',
    );
    assert.equal(await company.locator('literal').count(), 0);
    assert.equal(await company.locator('.overflow-marker').count(), 1);
    assert.match(await company.locator('title').textContent(), /full value is preserved/);
    assert.deepEqual(await bounds(p), before);
    await p.getByRole('tab', { name: 'Drawing', exact: true }).click();
    await pressAction(p, 'Undo', 'Undo complete');
    assert.notEqual(
      await company.locator('text.frame-value').getAttribute('aria-label'),
      'ACME <literal>\nSecond line\nThird line',
    );
    await pressAction(p, 'Redo', 'Redo complete');
    assert.equal(await company.locator('.overflow-marker').count(), 1);
    await pressAction(p, 'Undo', 'Undo complete');
    await open(p);
    assert.equal(await field(p, 'Paper width (µm)').getAttribute('readonly'), '');
    await preview(p);
    assert.equal(await dialog(p).locator('.sheet-draft-preview .frame-cell').count(), 8);
    assert.equal(await dialog(p).locator('.sheet-draft-preview .frame-border').count(), 1);
    await control(p, 'Close').click();
    await dialog(p).waitFor({ state: 'hidden' });
    await pressAction(p, 'Undo', 'Undo complete');
    assert.equal((await projectSheetIds(p)).length, 1);
    assert.deepEqual(p.errors, []);
    await p.close();
  });
  test('legacy tiny sheets migrate cleanly, retain their frame and are excluded from new saved-template choices', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const legacy = structuredClone(original);
    legacy.schema_version = 12;
    legacy.template_defaults = {
      schematic: 'standard-v1',
      cover: 'cover-v1',
      drawing_list: 'drawing-list-v1',
    };
    for (const doc of legacy.drawing_documents) doc.default_template = 'standard-v1';
    for (const row of legacy.sheets) {
      delete row.inherited_variant;
      row.template = 'cover-v1';
      row.kind = 'cover';
      row.placement = null;
      row.paper = { width_um: 1, height_um: 1, margins_um: [0, 0, 0, 0] };
    }
    await replaceProject(legacy);
    const p = await page({ electrical: false });
    assert.doesNotMatch(await p.title(), /^●/);
    assert.equal(JSON.parse(await readFile(project(), 'utf8')).schema_version, 12);
    await open(p);
    const choice = dialog(p).getByRole('combobox', { name: 'Sheet template', exact: true });
    const retained = await choice.inputValue();
    assert.match(retained, /^saved:/);
    assert.equal(await field(p, 'Paper width (µm)').inputValue(), '1');
    await preview(p);
    assert.match(await dialog(p).getByRole('alert').innerText(), /cannot fit/);
    assert.equal(await dialog(p).locator('.sheet-draft-preview .frame-cell').count(), 0);
    await control(p, 'Close').click();
    await dialog(p).waitFor({ state: 'hidden' });
    await open(p);
    await control(p, 'New sheet').click();
    await until(async () => !(await field(p, 'Sheet title').isDisabled()));
    assert.equal(await choice.locator(`option[value="${retained}"]`).count(), 0);
    assert.equal(await field(p, 'Paper width (µm)').inputValue(), '297000');
    await control(p, 'Close').click();
    await dialog(p).waitFor({ state: 'hidden' });
    await save(p);
    const saved = JSON.parse(await readFile(project(), 'utf8'));
    assert.equal(saved.schema_version, 13);
    assert.ok(saved.sheets[0].template.saved);
    assert.deepEqual(saved.sheets[0].paper, legacy.sheets[0].paper);
    assert.deepEqual(saved.drawing, legacy.drawing);
    assert.deepEqual(p.errors, []);
    await p.close();
    await replaceProject(original);
  });
}
