import { automaticForm } from './automatic-form.mjs';
import { assertDialogPresentation } from './dialog-presentation.mjs';
import { clickCommand } from './command-surface.mjs';
/** Real saved-revision reviews preserve unselected sheets and capture bodies before library loss. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile, writeFile, rm } from 'node:fs/promises';
import { dirname, resolve } from 'node:path';
export function registerTemplateAdoption({
  page,
  until,
  project,
  replaceProject,
  baseline,
  pressAction,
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
  const dialog = (p) => p.getByRole('dialog', { name: 'Review template revision', exact: true });
  async function setup(replaceVariant = false, mode = 'sheets') {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const path = resolve(dirname(project()), 'drawing-templates.json');
    const previous = await readFile(path).catch(() => null);
    const fixture = structuredClone(baseline());
    const source = fixture.template_revisions.find((r) => r.definition.endsWith('0901'));
    const variant = source.variants[0];
    const pin = {
      definition: source.definition,
      revision: source.revision,
      variant: variant.variant,
    };
    const first = fixture.sheets[0];
    first.template = { saved: pin };
    first.inherited_variant = null;
    first.paper = {
      width_um: variant.paper_um[0],
      height_um: variant.paper_um[1],
      margins_um: variant.margins_um,
    };
    const sibling = structuredClone(first);
    sibling.id = '00000000000000000000000000000a99';
    sibling.number = 'ADOPT2';
    sibling.title = 'Unselected sibling';
    fixture.sheets.push(sibling);
    fixture.drawing_documents.find((d) => d.sheets.includes(first.id)).sheets.push(sibling.id);
    const target = structuredClone(source);
    target.revision = '00000000000000000000000000000b01';
    for (const v of target.variants) {
      v.revision = target.revision;
      v.name = 'Reviewed revision';
      v.paper_um[0] += 23000;
      v.content_um[2] += 23000;
      for (const table of v.tables) table.bounds_um[0] += 23000;
      if (replaceVariant) v.variant = '00000000000000000000000000000b02';
    }
    if (mode === 'document') {
      const owner = fixture.drawing_documents.find((d) => d.sheets.includes(first.id));
      for (const sheet of fixture.sheets.filter(
        (s) => owner.sheets.includes(s.id) && s.id !== first.id && s.id !== sibling.id,
      )) {
        if (sheet.template === null) {
          sheet.template = structuredClone(owner.default_template);
          if (sheet.inherited_variant && sheet.template.saved)
            sheet.template.saved.variant = sheet.inherited_variant;
          sheet.inherited_variant = null;
        }
      }
      owner.default_template = { saved: pin };
      first.template = null;
      sibling.template = null;
    }
    if (mode === 'fields') {
      fixture.schema_version = 20;
      const oldId = '00000000000000000000000000000f01',
        nextId = '00000000000000000000000000000f02';
      const schema = (variant, id, label, kind, required, value) => {
        variant.schema_version = 9;
        variant.fields = [{ id, label, kind, required, default: value }];
        for (const cell of variant.tables[0].cells.slice(0, 2))
          cell.contents = [{ kind: 'field', value: `sheet.entry:${id}` }];
      };
      schema(source.variants[0], oldId, 'Old note', 'text', false, '7');
      schema(target.variants[0], nextId, 'New count', 'integer', true, null);
      first.entries = [{ definition: pin.definition, field: oldId, value: '42' }];
    }
    await writeFile(
      path,
      JSON.stringify({
        kind: 'ecad-template-library',
        schema_version: 1,
        revisions: [target],
        recommended: [],
      }),
    );
    await replaceProject(fixture);
    const p = await page({ electrical: false });
    const key = `saved:${target.definition}:${target.revision}:${target.variants[0].variant}`;
    return {
      p,
      path,
      first,
      target,
      key,
      restore: async () => {
        await p.close();
        if (previous) await writeFile(path, previous);
        else await rm(path, { force: true });
        await replaceProject(original);
      },
    };
  }
  async function open(p, target, key) {
    const menu = p
      .locator('.menubar .menu')
      .filter({ has: p.locator('summary', { hasText: 'Edit' }) });
    await menu.locator('summary').click();
    await menu.locator('[data-action="drawing.templates.update"]').click();
    await dialog(p).waitFor();
    await dialog(p)
      .getByRole('combobox', { name: 'Template family', exact: true })
      .selectOption(target.definition);
    await dialog(p)
      .getByRole('combobox', { name: 'Target template revision', exact: true })
      .selectOption(key);
  }
  test('Template revision review updates one sheet atomically with exact undo and offline reopening', async () => {
    const { p, path, first, target, key, restore } = await setup();
    try {
      const before = await snapshot(p);
      await open(p, target, key);
      await dialog(p)
        .getByRole('checkbox', { name: `Update sheet ${first.number}`, exact: true })
        .check();
      await automaticForm(dialog(p));
      await until(
        async () =>
          !(await dialog(p)
            .getByRole('button', { name: 'Apply template update', exact: true })
            .isDisabled()),
      );
      assert.ok((await dialog(p).locator('svg .frame-cell').count()) > 0);
      await dialog(p).getByRole('button', { name: 'Cancel', exact: true }).click();
      await dialog(p).waitFor({ state: 'hidden' });
      assert.deepEqual((await snapshot(p)).revision, before.revision);
      assert.equal((await snapshot(p)).dirty, before.dirty);
      await open(p, target, key);
      await dialog(p)
        .getByRole('checkbox', { name: `Update sheet ${first.number}`, exact: true })
        .check();
      await automaticForm(dialog(p));
      await until(
        async () =>
          !(await dialog(p)
            .getByRole('button', { name: 'Apply template update', exact: true })
            .isDisabled()),
      );
      await p.setViewportSize({ width: 960, height: 640 });
      await assertDialogPresentation(p, dialog(p), 'Apply template update');
      await p.screenshot({ path: resolve(root, 'target/ui/template-revision-dialog.png') });
      await p.setViewportSize({ width: 480, height: 640 });
      await assertDialogPresentation(p, dialog(p), 'Apply template update');
      await p.setViewportSize({ width: 960, height: 640 });
      await rm(path);
      await dialog(p).getByRole('button', { name: 'Apply template update', exact: true }).click();
      await dialog(p).waitFor({ state: 'hidden' });
      const after = await snapshot(p);
      assert.equal(after.sheets.find((s) => s.id === first.id).template, key);
      assert.deepEqual(
        after.sheets.filter((s) => s.id !== first.id),
        before.sheets.filter((s) => s.id !== first.id),
      );
      assert.deepEqual(after.scene, before.scene);
      assert.deepEqual(after.drawing_documents, before.drawing_documents);
      await pressAction(p, 'Undo', 'Undo complete');
      assert.deepEqual((await snapshot(p)).sheets, before.sheets);
      assert.deepEqual((await snapshot(p)).template_choices, before.template_choices);
      await pressAction(p, 'Redo', 'Redo complete');
      await pressAction(p, 'Save project', 'Project saved');
      const saved = JSON.parse(await readFile(project(), 'utf8'));
      await replaceProject(saved);
      await p.reload();
      await p.locator('.status-message').filter({ hasText: 'Ready' }).waitFor();
      assert.deepEqual((await snapshot(p)).sheets, after.sheets);
      assert.deepEqual(p.errors, []);
    } finally {
      await restore();
    }
  });
  test('Template revision review requires explicit mapping when a variant identity is absent', async () => {
    const { p, first, target, key, restore } = await setup(true);
    try {
      const before = await snapshot(p);
      await open(p, target, key);
      await dialog(p)
        .getByRole('checkbox', { name: `Update sheet ${first.number}`, exact: true })
        .check();
      const mapping = dialog(p).getByRole('combobox', {
        name: `Target variant for ${first.number}`,
        exact: true,
      });
      assert.equal(await mapping.inputValue(), '');
      await automaticForm(dialog(p));
      await until(async () =>
        (await dialog(p).getByRole('alert').innerText()).includes('Choose a target variant'),
      );
      assert.equal(
        await dialog(p)
          .getByRole('button', { name: 'Apply template update', exact: true })
          .isDisabled(),
        true,
      );
      await mapping.selectOption(target.variants[0].variant);
      await automaticForm(dialog(p));
      await until(
        async () =>
          !(await dialog(p)
            .getByRole('button', { name: 'Apply template update', exact: true })
            .isDisabled()),
      );
      await dialog(p).getByRole('button', { name: 'Cancel', exact: true }).click();
      await dialog(p).waitFor({ state: 'hidden' });
      assert.deepEqual((await snapshot(p)).sheets, before.sheets);
      assert.deepEqual((await snapshot(p)).revision, before.revision);
      assert.deepEqual(p.errors, []);
    } finally {
      await restore();
    }
  });
  test('Document default review includes every inheritor and retains inheritance and explicit overrides', async () => {
    const { p, first, target, key, restore } = await setup(false, 'document');
    try {
      const before = await snapshot(p);
      await open(p, target, key);
      await dialog(p)
        .getByRole('checkbox', { name: /^Update document / })
        .check();
      assert.equal(
        await dialog(p)
          .getByRole('checkbox', { name: `Update sheet ${first.number}`, exact: true })
          .isChecked(),
        true,
      );
      assert.equal(
        await dialog(p)
          .getByRole('checkbox', { name: `Update sheet ${first.number}`, exact: true })
          .isDisabled(),
        true,
      );
      await automaticForm(dialog(p));
      await until(
        async () =>
          !(await dialog(p)
            .getByRole('button', { name: 'Apply template update', exact: true })
            .isDisabled()),
      );
      await dialog(p).getByRole('button', { name: 'Apply template update', exact: true }).click();
      await dialog(p).waitFor({ state: 'hidden' });
      const after = await snapshot(p);
      assert.equal(after.sheets.find((s) => s.id === first.id).template, null);
      assert.equal(after.sheets.find((s) => s.number === 'ADOPT2').template, null);
      const owner =
        after.drawing_documents.find((d) => d.id === first.document) ??
        after.drawing_documents.find((d) => d.default_template === key);
      assert.equal(owner.default_template, key);
      assert.deepEqual(
        after.sheets.filter((s) => s.id !== first.id && s.number !== 'ADOPT2'),
        before.sheets.filter((s) => s.id !== first.id && s.number !== 'ADOPT2'),
      );
      await pressAction(p, 'Undo', 'Undo complete');
      assert.deepEqual((await snapshot(p)).sheets, before.sheets);
      assert.deepEqual((await snapshot(p)).drawing_documents, before.drawing_documents);
      await pressAction(p, 'Redo', 'Redo complete');
      assert.deepEqual((await snapshot(p)).sheets, after.sheets);
      assert.deepEqual(p.errors, []);
    } finally {
      await restore();
    }
  });
  test('Custom sheet fields map typed identities and retain removed values through undo and offline reopening', async () => {
    const { p, first, target, key, path, restore } = await setup(false, 'fields');
    try {
      const before = await snapshot(p);
      await open(p, target, key);
      await dialog(p)
        .getByRole('checkbox', { name: `Update sheet ${first.number}`, exact: true })
        .check();
      await automaticForm(dialog(p));
      await until(async () =>
        (await dialog(p).getByRole('alert').innerText()).includes('Required field'),
      );
      await dialog(p)
        .getByRole('combobox', { name: 'Value mapping New count', exact: true })
        .selectOption('source:00000000000000000000000000000f01');
      await automaticForm(dialog(p));
      await until(
        async () =>
          !(await dialog(p)
            .getByRole('button', { name: 'Apply template update', exact: true })
            .isDisabled()),
      );
      await rm(path);
      await dialog(p).getByRole('button', { name: 'Apply template update', exact: true }).click();
      await dialog(p).waitFor({ state: 'hidden' });
      const after = await snapshot(p);
      assert.equal(after.sheets.find((s) => s.id === first.id).entries.length, 2);
      assert.ok(after.sheets.find((s) => s.id === first.id).entries.every((v) => v.value === '42'));
      await pressAction(p, 'Undo', 'Undo complete');
      assert.deepEqual((await snapshot(p)).sheets, before.sheets);
      await pressAction(p, 'Redo', 'Redo complete');
      await pressAction(p, 'Save project', 'Project saved');
      const saved = JSON.parse(await readFile(project(), 'utf8'));
      assert.equal(saved.schema_version, 20);
      await replaceProject(saved);
      await p.reload();
      await p.locator('.status-message').filter({ hasText: 'Ready' }).waitFor();
      assert.deepEqual((await snapshot(p)).sheets, after.sheets);
      assert.deepEqual(p.errors, []);
    } finally {
      await restore();
    }
  });
  test('Custom sheet fields author stable bindings and edit sheet-owned multiline overrides', async () => {
    const { p, first, restore } = await setup();
    try {
      const before = await snapshot(p);
      await p.getByRole('tab', { name: 'Library', exact: true }).click();
      await p.getByRole('button', { name: 'Drawing templates', exact: true }).click();
      const editor = p.getByRole('region', { name: 'Drawing template editor', exact: true });
      const ribbon = p.getByRole('tabpanel', { name: 'Template', exact: true });
      await editor.waitFor();
      await clickCommand(p, 'New template', ribbon);
      await editor
        .getByRole('textbox', { name: 'Template name', exact: true })
        .fill('Fields authored in UI');
      await editor
        .getByRole('textbox', { name: 'Template name', exact: true })
        .press('Control+Enter');
      await until(
        async () =>
          (await snapshot(p)).template_editor.variants[0].name === 'Fields authored in UI',
      );
      await editor.getByText('Common drawing fields', { exact: true }).click();
      await editor.getByRole('button', { name: 'Drawing date', exact: true }).click();
      assert.equal(
        await editor.getByLabel('Field label 1', { exact: true }).inputValue(),
        'Drawing date',
      );
      await editor.getByRole('button', { name: 'Add custom text field', exact: true }).click();
      await editor
        .getByRole('textbox', { name: 'Field label 2', exact: true })
        .fill('Inspection note');
      await editor.getByRole('checkbox', { name: 'Use field default 2', exact: true }).check();
      await editor.getByRole('textbox', { name: 'Field default 2', exact: true }).fill('Draft');
      await editor.getByRole('button', { name: 'Apply properties', exact: true }).click();
      await until(
        async () =>
          (await snapshot(p)).template_editor.variants[0].fields[1]?.label === 'Inspection note',
      );
      let draft = (await snapshot(p)).template_editor;
      const [dateField, noteField] = draft.variants[0].fields;
      const field = noteField.id;
      assert.match(field, /^[0-9a-f]{32}$/);
      await editor.locator('[data-template-cell]').first().click({ button: 'right' });
      await p
        .getByRole('dialog', { name: 'Template object actions' })
        .getByRole('button', { name: 'Properties', exact: true })
        .click();
      await editor.getByRole('textbox', { name: 'Text and variables', exact: true }).fill('');
      await editor.getByRole('button', { name: 'Insert variable', exact: true }).click();
      await p
        .getByRole('dialog', { name: 'Insert variable', exact: true })
        .getByRole('button', { name: 'Sheet entry Inspection note', exact: true })
        .click();
      const variableInput = editor.getByRole('textbox', {
        name: 'Text and variables',
        exact: true,
      });
      assert.equal(await editor.locator('.variable-pill:visible').innerText(), 'Inspection note');
      await variableInput.press('Backspace');
      assert.equal(await variableInput.inputValue(), '');
      await variableInput.press(process.platform === 'darwin' ? 'Meta+z' : 'Control+z');
      assert.equal(await variableInput.inputValue(), `{{sheet.entry:${field}}}`);
      await editor.getByRole('button', { name: 'Apply properties', exact: true }).click();
      await until(async () =>
        (await snapshot(p)).template_editor.variants[0].tables[0].cells[0].contents.some(
          (r) => r.value === `sheet.entry:${field}`,
        ),
      );
      await clickCommand(p, 'Save template revision', ribbon);
      await until(async () => !(await snapshot(p)).template_editor.dirty);
      draft = (await snapshot(p)).template_editor;
      const [definition, revision] = draft.published.split(' / ');
      const key = `saved:${definition}:${revision}:${draft.variants[0].id}`;
      await clickCommand(p, 'Close template editor', ribbon);
      await editor.waitFor({ state: 'hidden' });
      const menu = p
        .locator('.menubar .menu')
        .filter({ has: p.locator('summary', { hasText: /^Edit$/ }) });
      await menu.locator('summary').click();
      await menu.locator('[data-action="drawing.sheets.edit"]').click();
      const sheets = p.getByRole('dialog', { name: 'Sheets and paper', exact: true });
      await sheets.waitFor();
      const choice = sheets.getByRole('combobox', { name: 'Sheet template', exact: true });
      await until(async () => !(await choice.isDisabled()));
      await choice.selectOption(key);
      const value = sheets.getByRole('textbox', {
        name: 'Sheet entry Inspection note',
        exact: true,
      });
      await sheets
        .getByRole('textbox', { name: 'Sheet entry Drawing date', exact: true })
        .fill('2026-12-04');
      assert.equal(await value.inputValue(), 'Draft');
      await value.fill('Checked\nSecond line');
      await until(
        async () =>
          !(await sheets.getByRole('button', { name: 'Apply sheet', exact: true }).isDisabled()),
      );
      await sheets.getByRole('button', { name: 'Apply sheet', exact: true }).click();
      await sheets.waitFor({ state: 'hidden' });
      const after = await snapshot(p);
      const entries = after.sheets.find((s) => s.id === first.id).entries;
      assert.equal(entries.find((entry) => entry.field === dateField.id).value, '2026-12-04');
      assert.equal(entries.find((entry) => entry.field === field).value, 'Checked\nSecond line');
      await pressAction(p, 'Save project', 'Project saved');
      const saved = JSON.parse(await readFile(project(), 'utf8'));
      assert.equal(saved.schema_version, 20);
      await pressAction(p, 'Undo', 'Undo complete');
      assert.deepEqual((await snapshot(p)).sheets, before.sheets);
      await pressAction(p, 'Redo', 'Redo complete');
      await pressAction(p, 'Save project', 'Project saved');
      await replaceProject(saved);
      await p.reload();
      await p.locator('.status-message').filter({ hasText: 'Ready' }).waitFor();
      assert.deepEqual((await snapshot(p)).sheets, after.sheets);
      await menu.locator('summary').click();
      await menu.locator('[data-action="drawing.sheets.edit"]').click();
      await sheets.waitFor();
      await until(async () => !(await choice.isDisabled()));
      await value.fill('Unapplied entry text');
      await sheets.getByRole('button', { name: 'Close', exact: true }).click();
      await sheets.waitFor({ state: 'hidden' });
      assert.deepEqual((await snapshot(p)).sheets, after.sheets);
      await pressAction(p, 'Save project', 'Project saved');
      assert.deepEqual(p.errors, []);
    } finally {
      await restore();
    }
  });
}
