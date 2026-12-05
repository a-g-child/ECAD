import { seedSymbol } from './symbol-fixture.mjs';
/** Category → symbol → revision browsing and publication use the real external catalogue. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile, rm, writeFile } from 'node:fs/promises';
import { dirname, resolve } from 'node:path';
export function registerSymbolLibrary({ page, until, project, replaceProject, baseline, root }) {
  test('Symbol library publishes searchable category and revision trees, edits exact revisions and preserves project state', async () => {
    const file = resolve(dirname(project()), 'symbols.json');
    const old = await readFile(file).catch(() => null);
    const original = JSON.parse(await readFile(project(), 'utf8'));
    await rm(file, { force: true });
    await replaceProject(structuredClone(baseline()));
    const p = await page({ electrical: false });
    const dialog = () => p.getByRole('dialog', { name: 'Symbol library', exact: true });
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
    const open = async () => {
      await p.getByRole('tab', { name: 'Library', exact: true }).click();
      await p.getByRole('button', { name: 'Symbol library', exact: true }).click();
      await dialog().waitFor();
      await until(
        async () =>
          !(await dialog().getByRole('button', { name: 'New symbol', exact: true }).isDisabled()),
      );
    };
    const click = async (name) => {
      await dialog().getByRole('button', { name, exact: true }).click();
    };
    const library = async () => JSON.parse(await readFile(file, 'utf8'));
    const initial = await snapshot();
    await open();
    await click('Manage categories');
    await dialog()
      .getByRole('textbox', { name: 'Category name', exact: true })
      .fill('Unsaved category');
    await dialog()
      .getByText('Unsaved changes', { exact: true })
      .filter({ visible: true })
      .waitFor();
    await click('Close library');
    assert.equal(await dialog().isVisible(), true);
    await click('Revert category fields');
    await until(
      async () =>
        !(await dialog().getByRole('textbox', { name: 'Category name', exact: true }).isDisabled()),
    );
    await dialog().getByRole('textbox', { name: 'Category name', exact: true }).fill('Connectors');
    await click('Save category');
    await until(async () => (await library()).categories.length === 1);
    await dialog()
      .getByRole('textbox', { name: 'Search symbol library', exact: true })
      .fill('connectors');
    await dialog().getByRole('treeitem', { name: 'Connectors', exact: true }).waitFor();
    await dialog().getByRole('textbox', { name: 'Search symbol library', exact: true }).fill('');
    await click('New symbol');
    await dialog().waitFor({ state: 'hidden' });
    const symbol = p.getByRole('tabpanel', { name: 'Symbol definition', exact: true });
    await symbol.waitFor();
    await seedSymbol(p, until, snapshot);
    const name = p.getByRole('textbox', { name: 'Symbol name', exact: true });
    await name.fill('Library relay');
    await name.press('ControlOrMeta+Enter');
    await until(async () => (await snapshot()).symbol_editor.name === 'Library relay');
    await p.locator('button[data-action="symbol.library.publish"]').click();
    await dialog().waitFor();
    await until(
      async () =>
        !(await dialog()
          .getByRole('button', { name: 'Save current draft to library', exact: true })
          .isDisabled()),
    );
    const category = (await library()).categories[0].id;
    await dialog()
      .getByRole('combobox', { name: 'Symbol category', exact: true })
      .selectOption(category);
    await dialog()
      .getByRole('textbox', { name: 'Symbol description', exact: true })
      .fill('Control coil');
    await dialog()
      .getByRole('combobox', { name: 'Symbol tags', exact: true })
      .fill('relay, control');
    await dialog().locator('.symbol-library-details').getByRole('status').waitFor();
    await click('Save current draft to library');
    await until(async () => (await library()).revisions.length === 1);
    await click('Close library');
    await name.fill('Library relay revised');
    await name.press('ControlOrMeta+Enter');
    await until(async () => (await snapshot()).symbol_editor.name === 'Library relay revised');
    await p.locator('button[data-action="symbol.library.publish"]').click();
    await dialog().waitFor();
    await until(
      async () =>
        (await dialog()
          .getByRole('textbox', { name: 'Symbol description', exact: true })
          .inputValue()) === 'Control coil',
    );
    assert.equal(
      await dialog().getByRole('combobox', { name: 'Symbol category', exact: true }).inputValue(),
      category,
    );
    for (const tag of ['relay', 'control']) {
      assert.equal(
        await dialog()
          .getByRole('button', { name: 'Remove tag ' + tag, exact: true })
          .count(),
        1,
      );
    }
    await click('Save current draft to library');
    await until(async () => (await library()).revisions.length === 2);
    await click('Close library');
    await open();
    const search = dialog().getByRole('textbox', { name: 'Search symbol library', exact: true });
    await search.fill('control coil');
    const tree = dialog().getByRole('tree', {
      name: 'Symbol categories and revisions',
      exact: true,
    });
    await tree.getByRole('treeitem', { name: 'Library relay revised', exact: true }).click();
    const revisions = dialog().getByRole('combobox', { name: 'Symbol revision', exact: true });
    assert.equal(await revisions.locator('option').count(), 2);
    const earlier = await revisions
      .locator('option')
      .filter({ hasText: /^Revision 1/ })
      .getAttribute('value');
    await revisions.selectOption(earlier);
    assert.equal(await dialog().locator('.symbol-library-list tbody tr').count(), 1);
    await click('Recommend revision');
    await until(
      async () =>
        (await library()).definitions[0].recommended ===
        (await library()).revisions.find((r) => r.number === 1).body.reference.revision,
    );
    await click('Delete symbol');
    const deletion = p.getByRole('dialog', { name: 'Delete symbol', exact: true });
    assert.match(await deletion.innerText(), /all 2 library revisions/);
    await deletion.getByRole('button', { name: 'Cancel' }).click();
    assert.equal((await library()).revisions.length, 2);
    await p.screenshot({ path: resolve(root, 'target/ui/symbol-library-revisions.png') });
    // Opening the selected earlier body preserves that exact published revision.
    await click('Edit symbol');
    await dialog().waitFor({ state: 'hidden' });
    await until(async () => (await snapshot()).symbol_editor.name === 'Library relay');
    assert.deepEqual((await snapshot()).scene, initial.scene);
    assert.deepEqual((await snapshot()).revision, initial.revision);
    await p.locator('.editor-tab.active .editor-tab-close').click();
    await until(async () => (await snapshot()).symbol_tabs.length === 1);
    // Closing this revision retains the other open draft; choose the placement sheet explicitly.
    await p
      .getByRole('tablist', { name: 'Open visual editors' })
      .locator('[role="tab"][data-editor-key^="sheet:"]')
      .first()
      .click();
    await until(async () => !(await snapshot()).symbol_editor);
    await open();
    await dialog()
      .getByRole('textbox', { name: 'Search symbol library', exact: true })
      .fill('control coil');
    const selectedKey = (await library()).revisions.find((r) => r.number === 1).body.reference;
    const key = `${selectedKey.definition}:${selectedKey.revision}`;
    await dialog().getByRole('treeitem', { name: 'Library relay', exact: true }).click();
    await revisions.selectOption(earlier);
    await click('Place with options…');
    const placement = p.getByRole('dialog', { name: 'Place symbol', exact: true });
    await placement.waitFor();
    assert.equal(await placement.locator('.symbol-body-preview').getAttribute('data-symbol'), key);
    await placement.getByRole('textbox', { name: 'Designation', exact: true }).fill('-LIB-UI');
    await placement.getByRole('textbox', { name: 'Origin X', exact: true }).fill('20000');
    await placement.getByRole('textbox', { name: 'Origin Y', exact: true }).fill('20000');
    await placement.getByRole('button', { name: 'Place device', exact: true }).click();
    await until(async () => (await snapshot()).scene.some((r) => r.label === '-LIB-UI'));
    assert.equal((await snapshot()).scene.find((r) => r.label === '-LIB-UI').symbol.source, key);
    await open();
    await dialog()
      .locator('.symbol-library-tree [data-tree-key="library:' + selectedKey.definition + '"]')
      .click({ button: 'right' });
    await p
      .getByRole('dialog', { name: 'Symbol actions' })
      .getByRole('button', { name: 'Delete symbol' })
      .click();
    await deletion.getByRole('button', { name: 'Delete symbol' }).click();
    await until(async () => (await library()).definitions.length === 0);
    assert.equal((await library()).revisions.length, 0);
    assert.equal(await tree.getByRole('treeitem', { name: /^Removed/ }).count(), 0);
    assert.equal((await snapshot()).scene.find((r) => r.label === '-LIB-UI').symbol.source, key);
    assert.deepEqual(p.errors, []);
    await p.close();
    if (old) await writeFile(file, old);
    else await rm(file, { force: true });
    await replaceProject(original);
  });
}
