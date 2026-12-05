/** Saved bodies are shared by creation, reassignment and defaults without opening a draft. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile, writeFile, rm } from 'node:fs/promises';
import { dirname, resolve } from 'node:path';
export function registerSavedTemplateChooser({
  page,
  until,
  project,
  replaceProject,
  baseline,
  root,
}) {
  const snapshot = (p) =>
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
  async function menu(p, name, action) {
    const entry = p
      .locator('.menubar .menu')
      .filter({ has: p.locator('summary', { hasText: name }) });
    await entry.locator('summary').click();
    await entry.locator(`[data-action="${action}"]`).click();
  }
  async function setup() {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const path = resolve(dirname(project()), 'drawing-templates.json');
    const previous = await readFile(path).catch(() => null);
    let body = await readFile(
      resolve(root, 'crates/ecad-adapters/tests/fixtures/authoring-saved-templates-v1.json'),
      'utf8',
    );
    body = body
      .replaceAll('00000000000000000000000000000901', '00000000000000000000000000000a01')
      .replaceAll('00000000000000000000000000000902', '00000000000000000000000000000a02');
    const library = JSON.parse(body);
    for (const revision of library.revisions)
      for (const variant of revision.variants) variant.name = 'Shared chooser saved template';
    await writeFile(path, JSON.stringify(library));
    await replaceProject(structuredClone(baseline()));
    const p = await page({ electrical: false });
    return {
      p,
      path,
      restore: async () => {
        await p.close();
        if (previous) await writeFile(path, previous);
        else await rm(path, { force: true });
        await replaceProject(original);
      },
    };
  }
  async function openSheets(p) {
    const reply = p.waitForResponse(
      (r) => r.url().endsWith('/bridge') && r.request().postDataJSON()?.type === 'saved_templates',
    );
    await menu(p, 'Edit', 'drawing.sheets.edit');
    const catalog = (await (await reply).json()).ok.project_templates;
    const dialog = p.getByRole('dialog', { name: 'Sheets and paper', exact: true });
    await until(
      async () => !(await dialog.getByRole('button', { name: 'Close', exact: true }).isDisabled()),
    );
    return { dialog, catalog };
  }
  test('Shared saved-template chooser reassigns with exact identity, cancellation, undo and offline reopening', async () => {
    const { p, path, restore } = await setup();
    try {
      const before = await snapshot(p);
      const first = await openSheets(p);
      const choice = first.catalog.saved.find((r) => r.source === 'Library');
      assert.ok(choice);
      const selectedFamily = first.dialog
        .getByLabel('Sheet template', { exact: true })
        .locator('optgroup')
        .filter({ has: p.locator(`option[value="${choice.key}"]`) });
      assert.ok((await selectedFamily.getAttribute('label')).startsWith(choice.family));
      await first.dialog
        .getByRole('combobox', { name: 'Sheet template', exact: true })
        .selectOption(choice.key);
      const details = first.dialog.locator('.saved-template-choice details');
      await details.locator('summary').click();
      assert.match(await details.innerText(), new RegExp(choice.revision));
      assert.ok((await details.locator('svg .frame-cell').count()) > 0);
      assert.match(await details.locator('summary').innerText(), /Saved · Library/);
      assert.equal((await snapshot(p)).template_tab, null);
      await first.dialog.getByRole('button', { name: 'Close', exact: true }).click();
      assert.deepEqual((await snapshot(p)).revision, before.revision);
      const { dialog } = await openSheets(p);
      await dialog
        .getByRole('combobox', { name: 'Sheet template', exact: true })
        .selectOption(choice.key);
      await until(
        async () =>
          !(await dialog.getByRole('button', { name: 'Apply sheet', exact: true }).isDisabled()),
      );
      await rm(path); // The reviewed/captured body remains exact even after its source disappears.
      await dialog.getByRole('button', { name: 'Apply sheet', exact: true }).click();
      await dialog.waitFor({ state: 'hidden' });
      const after = await snapshot(p);
      assert.equal(after.sheets[0].template, choice.key);
      assert.deepEqual(after.sheets.slice(1), before.sheets.slice(1));
      assert.deepEqual(after.scene, before.scene);
      await p.locator('.quick-access [data-action="document.save"]').click();
      await until(async () => !(await snapshot(p)).dirty);
      const saved = JSON.parse(await readFile(project(), 'utf8'));
      await p.locator('.quick-access [data-action="document.undo"]').click();
      await until(
        async () => JSON.stringify((await snapshot(p)).sheets) === JSON.stringify(before.sheets),
      );
      assert.deepEqual((await snapshot(p)).template_choices, before.template_choices);
      await p.locator('.quick-access [data-action="document.redo"]').click();
      await until(async () => (await snapshot(p)).sheets[0].template === choice.key);
      await replaceProject(saved);
      await p.reload();
      await p.locator('.status-message').filter({ hasText: 'Ready' }).waitFor();
      assert.deepEqual((await snapshot(p)).sheets, after.sheets);
      const offline = await openSheets(p);
      assert.ok(offline.catalog.saved.some((r) => r.key === choice.key && r.source === 'Project'));
      assert.match(await offline.dialog.innerText(), /Project copies remain available/);
      await offline.dialog.getByRole('button', { name: 'Close', exact: true }).click();
      assert.deepEqual(p.errors, []);
    } finally {
      await restore();
    }
  });
  test('Shared saved-template defaults import only on Apply and affect future sheets with no authoring draft', async () => {
    const { p, restore } = await setup();
    try {
      const before = await snapshot(p);
      const response = p.waitForResponse(
        (r) =>
          r.url().endsWith('/bridge') &&
          r.request().postDataJSON()?.action === 'document.metadata.edit',
      );
      await menu(p, 'File', 'document.metadata.edit');
      const catalog = (await (await response).json()).ok.project_templates;
      const library = catalog.saved.filter((r) => r.source === 'Library');
      assert.equal(library.length, 2);
      assert.equal(library[0].preview.name, library[1].preview.name);
      assert.notEqual(library[0].revision, library[1].revision);
      const dialog = p.getByRole('dialog', { name: 'Project properties', exact: true });
      const selector = dialog.getByRole('combobox', { name: 'Cover template', exact: true });
      await selector.selectOption(library[1].key);
      await dialog.getByRole('button', { name: 'Cancel', exact: true }).click();
      assert.deepEqual((await snapshot(p)).revision, before.revision);
      await menu(p, 'File', 'document.metadata.edit');
      await selector.selectOption(library[1].key);
      await dialog.getByRole('button', { name: 'Apply properties', exact: true }).click();
      await dialog.waitFor({ state: 'hidden' });
      const after = await snapshot(p);
      assert.deepEqual(after.sheets, before.sheets);
      assert.equal(after.template_tab, null);
      await p.locator('.quick-access [data-action="document.undo"]').click();
      await until(
        async () =>
          JSON.stringify((await snapshot(p)).template_choices) ===
          JSON.stringify(before.template_choices),
      );
      await p.locator('.quick-access [data-action="document.redo"]').click();
      await until(
        async () =>
          JSON.stringify((await snapshot(p)).template_choices) ===
          JSON.stringify(after.template_choices),
      );
      await menu(p, 'File', 'drawing.sheet.new_cover');
      const sheet = p.getByRole('dialog', { name: 'Sheets and paper', exact: true });
      await until(
        async () => !(await sheet.getByRole('button', { name: 'Close', exact: true }).isDisabled()),
      );
      assert.equal(
        await sheet.getByRole('combobox', { name: 'Sheet template', exact: true }).inputValue(),
        library[1].key,
      );
      await sheet.getByRole('button', { name: 'Close', exact: true }).click();
      assert.deepEqual(p.errors, []);
    } finally {
      await restore();
    }
  });
}
