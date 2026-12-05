import { clickCommand, commandControl } from './command-surface.mjs';
/** Template editor is a real separate Rust document and publishes through the local library store. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { resolve, dirname } from 'node:path';
const primary = process.platform === 'darwin' ? 'Meta' : 'Control';
export function registerTemplateEditorTests({ page, button, until, project, root, pressAction }) {
  const editor = (p) => p.getByRole('region', { name: 'Drawing template editor', exact: true });
  const ribbon = (p) => p.getByRole('tabpanel', { name: 'Template', exact: true });
  const field = (p, name) => editor(p).getByRole('textbox', { name, exact: true });
  async function open(p) {
    await p.getByRole('tab', { name: 'Library', exact: true }).click();
    await button(p, 'Drawing templates').click();
    await editor(p).waitFor();
    await until(
      async () =>
        !(await ribbon(p)
          .getByRole('button', { name: 'Draw template text', exact: true })
          .isDisabled()),
    );
  }
  async function ready(p) {
    await until(
      async () =>
        !(await editor(p)
          .getByRole('button', { name: 'Apply properties', exact: true })
          .isDisabled()),
    );
  }
  async function apply(p) {
    await editor(p).getByRole('button', { name: 'Apply properties', exact: true }).click();
    await p.waitForFunction(
      () => document.querySelector('.status-message')?.textContent === 'Template updated',
    );
    await ready(p);
  }
  async function command(p, name, message) {
    await clickCommand(p, name, ribbon(p));
    if (message)
      await p.waitForFunction(
        (s) => document.querySelector('.status-message')?.textContent === s,
        message,
      );
    await ready(p);
  }
  test('visible New and Save template controls publish the edited name directly to the library', async () => {
    const p = await page({ electrical: false });
    await open(p);
    await editor(p).getByRole('button', { name: 'New template', exact: true }).click();
    await until(
      async () => (await field(p, 'Template name').inputValue()) === 'New drawing template',
    );
    await field(p, 'Template name').fill('Workshop drawing template');
    await editor(p).getByRole('button', { name: 'Save template to library' }).click();
    await editor(p)
      .locator('[data-template-key]')
      .filter({ hasText: 'Workshop drawing template' })
      .waitFor();
    assert.doesNotMatch(await p.title(), /^●/);
    await clickCommand(p, 'Close template editor', ribbon(p));
    await editor(p).waitFor({ state: 'hidden' });
    await p.close();
  });
  test('library template view has contextual ribbon/properties, independent history and explicit saved project import', async () => {
    const p = await page({ electrical: false });
    await pressAction(p, 'Save project', 'Project saved');
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const workspace = await p.locator('.workspace').boundingBox();
    await open(p);
    assert.equal((await p.locator('.ribbon').boundingBox()).height, 96);
    assert.deepEqual(await p.locator('.workspace').boundingBox(), workspace);
    await command(p, 'New template', 'New template draft');
    assert.match(await p.title(), /^●/);
    await field(p, 'Template name').fill('Browser template\nCompany sheet');
    await apply(p);
    const first = editor(p).locator('[data-template-cell]').first();
    await first.click({ button: 'right' });
    await p
      .getByRole('dialog', { name: 'Template object actions' })
      .getByRole('button', { name: 'Properties', exact: true })
      .click();
    await field(p, 'Cell caption').fill('Organization\nOffice');
    await apply(p);
    await field(p, 'Text and variables').fill('Literal company\nSecond line');
    await apply(p);
    assert.equal(
      await editor(p)
        .locator('.template-preview .frame-cell')
        .first()
        .locator('text.frame-value')
        .getAttribute('aria-label'),
      'Literal company\nSecond line',
    );
    await command(p, 'Save template revision', 'Template revision saved');
    assert.doesNotMatch(await p.title(), /^●/);
    let stored = JSON.parse(await readFile(project(), 'utf8'));
    assert.deepEqual(stored, original);
    await editor(p).getByRole('img', { name: 'Template paper preview' }).focus();
    await p.keyboard.press(`${primary}+z`);
    await until(async () => /^●/.test(await p.title()));
    await editor(p).getByRole('img', { name: 'Template paper preview' }).focus();
    await p.keyboard.press(`${primary}+Shift+z`);
    await until(async () => !/^●/.test(await p.title()));
    await command(
      p,
      'Add saved revision to project',
      'Saved template added to project; existing sheets retain their revision',
    );
    await p.setViewportSize({ width: 960, height: 640 });
    assert.equal(
      await p.locator('.workspace').evaluate((n) => n.scrollWidth > n.clientWidth),
      false,
    );
    assert.equal((await p.locator('.ribbon').boundingBox()).height, 96);
    await p.screenshot({ path: resolve(root, 'target/ui/template-editor.png') });
    await clickCommand(p, 'Close template editor', ribbon(p));
    await editor(p).waitFor({ state: 'hidden' });
    assert.equal(
      await p.getByRole('tab', { name: 'Library', exact: true }).getAttribute('aria-selected'),
      'true',
    );
    assert.match(await p.title(), /^●/);
    await p.setViewportSize({ width: 1360, height: 880 });
    await pressAction(p, 'Undo', 'Undo complete');
    assert.doesNotMatch(await p.title(), /^●/);
    const library = JSON.parse(
      await readFile(resolve(dirname(project()), 'drawing-templates.json'), 'utf8'),
    );
    assert.ok(
      library.revisions.some((r) =>
        r.variants.some((v) => v.name === 'Browser template\nCompany sheet'),
      ),
    );
    await pressAction(p, 'Save project', 'Project saved');
    stored = JSON.parse(await readFile(project(), 'utf8'));
    assert.deepEqual(stored, original);
    assert.deepEqual(p.errors, []);
    await p.close();
  });
  test('project explorer adds a sheet directly from a saved library template without manual import', async () => {
    const p = await page({ electrical: false });
    await pressAction(p, 'Save project', 'Project saved');
    const before = JSON.parse(await readFile(project(), 'utf8'));
    await open(p);
    await command(p, 'New template', 'New template draft');
    await field(p, 'Template name').fill('Explorer saved template');
    await apply(p);
    await command(p, 'Save template revision', 'Template revision saved');
    await clickCommand(p, 'Close template editor', ribbon(p));
    await editor(p).waitFor({ state: 'hidden' });
    const sheets = p.getByRole('dialog', { name: 'Sheets and paper', exact: true });
    const add = async () => {
      await p.locator('.tree .project-root > summary').click({ button: 'right' });
      await p
        .getByRole('dialog', { name: 'Project menu', exact: true })
        .getByRole('button', { name: 'Schematic sheet…', exact: true })
        .click();
      await sheets.waitFor();
      await until(
        async () =>
          !(await sheets.getByRole('button', { name: 'Close', exact: true }).isDisabled()),
      );
      const picker = sheets.getByRole('combobox', { name: 'Sheet template', exact: true });
      const choice = await picker
        .locator('option')
        .evaluateAll(
          (options) =>
            options.find((o) => o.textContent.startsWith('Explorer saved template · Library ·'))
              .value,
        );
      await picker.selectOption(choice);
      return choice;
    };
    await add();
    await sheets.getByRole('button', { name: 'Close', exact: true }).click();
    assert.doesNotMatch(await p.title(), /^●/);
    assert.deepEqual(JSON.parse(await readFile(project(), 'utf8')), before);
    const choice = await add();
    await until(
      async () =>
        !(await sheets.getByRole('button', { name: 'Apply sheet', exact: true }).isDisabled()),
    );
    await sheets.getByRole('button', { name: 'Apply sheet', exact: true }).click();
    await sheets.waitFor({ state: 'hidden' });
    await pressAction(p, 'Save project', 'Project saved');
    const saved = JSON.parse(await readFile(project(), 'utf8'));
    assert.equal(saved.sheets.length, before.sheets.length + 1);
    const added = saved.sheets.find((s) => !before.sheets.some((old) => old.id === s.id));
    const ref = added.template.saved;
    assert.equal(choice, `saved:${ref.definition}:${ref.revision}:${ref.variant}`);
    await pressAction(p, 'Undo', 'Undo complete');
    await pressAction(p, 'Save project', 'Project saved');
    assert.deepEqual(JSON.parse(await readFile(project(), 'utf8')), before);
    await pressAction(p, 'Redo', 'Redo complete');
    await pressAction(p, 'Save project', 'Project saved');
    assert.deepEqual(JSON.parse(await readFile(project(), 'utf8')), saved);
    // Leave the shared fixture intact for following workflows.
    await pressAction(p, 'Undo', 'Undo complete');
    await pressAction(p, 'Save project', 'Project saved');
    assert.deepEqual(p.errors, []);
    await p.close();
  });
  test('template duplicate and save as new keep source revisions and project sheets intact', async () => {
    const p = await page({ electrical: false });
    await pressAction(p, 'Save project', 'Project saved');
    const original = await readFile(project(), 'utf8');
    await open(p);
    await editor(p).locator('[data-template-key]').first().click({ button: 'right' });
    await editor(p)
      .getByRole('dialog', { name: 'Template actions' })
      .getByRole('button', { name: 'Duplicate selected template' })
      .click();
    await until(async () => /^●/.test(await p.title()));
    assert.match(await p.title(), /^●/);
    await field(p, 'Template name').fill('Independent browser template');
    await apply(p);
    await command(p, 'Save template revision', 'Template revision saved');
    const path = resolve(dirname(project()), 'drawing-templates.json');
    const source = JSON.parse(await readFile(path, 'utf8'));
    await field(p, 'Template name').fill('Saved as another definition');
    await apply(p);
    await command(
      p,
      'Save as new template',
      'Saved as a new template; existing sheets retain their revision',
    );
    assert.doesNotMatch(await p.title(), /^●/);
    const saved = JSON.parse(await readFile(path, 'utf8'));
    assert.equal(saved.revisions.length, source.revisions.length + 1);
    for (const revision of source.revisions) {
      assert.ok(saved.revisions.some((r) => JSON.stringify(r) === JSON.stringify(revision)));
    }
    const old = source.revisions.find((r) =>
      r.variants.some((v) => v.name === 'Independent browser template'),
    );
    const copy = saved.revisions.find((r) =>
      r.variants.some((v) => v.name === 'Saved as another definition'),
    );
    assert.notEqual(copy.definition, old.definition);
    assert.equal(await readFile(project(), 'utf8'), original);
    await editor(p).getByRole('img', { name: 'Template paper preview' }).focus();
    await p.keyboard.press(`${primary}+z`);
    await until(async () => /^●/.test(await p.title()));
    assert.equal(await field(p, 'Template name').inputValue(), 'Independent browser template');
    await editor(p).getByRole('img', { name: 'Template paper preview' }).focus();
    await p.keyboard.press(`${primary}+Shift+z`);
    await until(async () => !/^●/.test(await p.title()));
    await command(
      p,
      'Save as new template',
      'Saved as a new template; existing sheets retain their revision',
    );
    const names = await editor(p).locator('[data-template-key]').allTextContents();
    const matches = names.filter((name) => name.startsWith('Saved as another definition'));
    assert.equal(matches.length, 2);
    assert.equal(new Set(matches).size, 2);
    await editor(p).getByText('Saved template revision', { exact: true }).click();
    assert.match(
      await editor(p).locator('.saved-template-details').innerText(),
      /Published: [0-9a-f]+ \/ [0-9a-f]+/,
    );
    const search = editor(p).getByRole('searchbox', { name: 'Search templates' });
    await search.fill('Independent browser template');
    const row = editor(p).locator('[data-template-key]');
    assert.equal(await row.count(), 1);
    await row.click({ button: 'right' });
    await editor(p)
      .getByRole('dialog', { name: 'Template actions' })
      .getByRole('button', { name: 'Delete library template' })
      .click();
    const confirm = editor(p).getByRole('dialog', { name: 'Delete template', exact: true });
    await confirm.getByRole('button', { name: 'Cancel' }).click();
    const beforeDelete = JSON.parse(await readFile(path, 'utf8'));
    await editor(p).getByRole('button', { name: 'Delete library template' }).click();
    await confirm.getByRole('button', { name: 'Delete template' }).click();
    await editor(p).getByText('No matching templates').waitFor();
    const afterDelete = JSON.parse(await readFile(path, 'utf8'));
    assert.deepEqual(
      afterDelete.revisions,
      beforeDelete.revisions.filter((r) => r.definition !== old.definition),
    );
    assert.equal(await readFile(project(), 'utf8'), original);
    await p.setViewportSize({ width: 960, height: 640 });
    assert.equal(
      await p.locator('.workspace').evaluate((n) => n.scrollWidth > n.clientWidth),
      false,
    );
    await clickCommand(p, 'Close template editor', ribbon(p));
    await editor(p).waitFor({ state: 'hidden' });
    assert.doesNotMatch(await p.title(), /^●/);
    assert.deepEqual(p.errors, []);
    await p.close();
  });
  test('template invalid properties retain fields, text owns shortcuts and explicit discard returns safely', async () => {
    const p = await page({ electrical: false });
    const original = await readFile(project(), 'utf8');
    await open(p);
    await command(p, 'New template', 'New template draft');
    await editor(p).getByText('Advanced paper settings', { exact: true }).click();
    await field(p, 'Paper width (µm)').fill('0');
    await editor(p).getByRole('button', { name: 'Apply properties', exact: true }).click();
    await until(async () => (await editor(p).getByRole('alert').innerText()).includes('positive'));
    assert.equal(await field(p, 'Paper width (µm)').inputValue(), '0');
    await editor(p).getByRole('button', { name: 'Revert fields', exact: true }).click();
    await p.waitForFunction(
      () => document.querySelector('.status-message')?.textContent === 'Template fields reverted',
    );
    assert.equal(await field(p, 'Paper width (µm)').inputValue(), '297000');
    await field(p, 'Template name').fill('Uncommitted name');
    await field(p, 'Template name').press(`${primary}+z`);
    assert.equal(await commandControl(p, 'Undo').isDisabled(), true);
    await clickCommand(p, 'Discard template draft', ribbon(p));
    await editor(p).waitFor({ state: 'hidden' });
    assert.doesNotMatch(await p.title(), /^●/);
    assert.equal(await readFile(project(), 'utf8'), original);
    assert.deepEqual(p.errors, []);
    await p.close();
  });
}
