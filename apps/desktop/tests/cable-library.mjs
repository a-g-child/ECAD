/** Cable catalogue publication and project creation are separate real Rust-backed workflows. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { resolve } from 'node:path';
export function registerCableLibrary({ page, until, project, root }) {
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
  const library = (p) =>
    p.evaluate(
      async () =>
        (
          await (
            await fetch('/bridge', {
              method: 'POST',
              headers: { 'Content-Type': 'application/json' },
              body: '{"type":"cable_library","request":{"operation":"query"}}',
            })
          ).json()
        ).ok.cable_library,
    );
  const dialog = (p) => p.getByRole('main', { name: 'Cable library', exact: true });
  const open = async (p) => {
    await p.getByRole('tab', { name: 'Library', exact: true }).click();
    await p.getByRole('button', { name: 'Cable library', exact: true }).click();
    await dialog(p).waitFor();
  };
  const button = (p, name) => dialog(p).getByRole('button', { name, exact: true });
  const save = async (p) => {
    const before = (await library(p)).token;
    await button(p, 'Save cable to library').click();
    await until(async () => (await library(p)).token !== before);
  };
  test('Cable library column widths support drag, keyboard, reload and reset without sorting', async () => {
    const p = await page();
    try {
      await open(p);
      const inspector = dialog(p).locator('.cable-library-inspector');
      const paneBottom = await inspector.evaluate((el) => el.getBoundingClientRect().bottom);
      const footerBottom = () =>
        inspector.locator('.settings-actions').evaluate((el) => el.getBoundingClientRect().bottom);
      assert.equal(await footerBottom(), paneBottom);
      await inspector
        .locator('.catalogue-inspector-body')
        .evaluate((el) => el.scrollTo(0, el.scrollHeight));
      assert.equal(await footerBottom(), paneBottom);
      const edge = dialog(p).getByRole('separator', { name: 'Resize Cable type column' });
      const table = dialog(p).getByRole('table', { name: 'Cable types' });
      const column = table.getByRole('columnheader').first();
      const width = async () => (await column.boundingBox()).width;
      await edge.click({ trial: true });
      const original = await width();
      const bounds = await edge.boundingBox();
      await p.mouse.move(bounds.x + 3, bounds.y + 6);
      await p.mouse.down();
      await p.mouse.move(bounds.x + 23, bounds.y + 6);
      await p.mouse.up();
      assert.ok((await width()) > original);
      await edge.press('Home');
      await edge.press('ArrowRight');
      const chosen = await width();
      assert.ok(chosen < original);
      assert.equal(await column.getAttribute('aria-sort'), 'ascending');
      const pane = dialog(p).getByRole('separator', { name: 'Resize cable categories pane' });
      const sidebar = dialog(p).locator('.cable-library-sidebar');
      const before = await sidebar.boundingBox();
      const grip = await pane.boundingBox();
      await p.mouse.move(grip.x + 2, grip.y + 16);
      await p.mouse.down();
      await p.mouse.move(grip.x + 52, grip.y + 16);
      await p.mouse.up();
      assert.ok((await sidebar.boundingBox()).width > before.width + 40);
      const sidebarWidth = (await sidebar.boundingBox()).width;
      await p.reload();
      await open(p);
      await until(async () => (await sidebar.boundingBox()).width === sidebarWidth);
      await pane.dblclick();
      await p.reload();
      await open(p);
      assert.equal(await width(), chosen);
      await button(p, 'Reset column widths').click();
      assert.equal(await width(), original);
      const heading = (name) => table.getByRole('button', { name, exact: true });
      const resultHeader = dialog(p).locator('.cable-library-results .cable-results-heading');
      assert.ok(
        await resultHeader.getByRole('textbox', { name: 'Search cable library' }).isVisible(),
      );
      await resultHeader.getByRole('button', { name: 'Choose visible columns' }).click();
      await dialog(p).getByRole('checkbox', { name: 'Description', exact: true }).click();
      await heading('Description').dragTo(heading('Cable type'));
      assert.equal(await column.getByRole('button').textContent(), 'Description');
      await p.reload();
      await open(p);
      assert.equal(await column.getByRole('button').textContent(), 'Description');
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
    }
  });
  test('Cable library browses nested user categories, tags, named properties and portable photos then creates exact real cores', async () => {
    const p = await page();
    try {
      const before = await snapshot(p);
      await open(p);
      const workbench = p.locator('#app');
      assert.equal(await workbench.evaluate((node) => node.inert), true);
      assert.deepEqual(await dialog(p).boundingBox(), { x: 0, y: 0, ...p.viewportSize() });
      const coresHeader = dialog(p).getByRole('columnheader', { name: 'Cores' });
      await coresHeader.getByRole('button').click();
      assert.equal(await coresHeader.getAttribute('aria-sort'), 'ascending');
      await coresHeader.getByRole('button').press('Enter');
      assert.equal(await coresHeader.getAttribute('aria-sort'), 'descending');
      await button(p, 'Manage cable categories').click();
      await dialog(p).getByRole('textbox', { name: 'Category name', exact: true }).fill('Data');
      await button(p, 'Save cable category').click();
      await until(async () => (await library(p)).categories.some((c) => c.name === 'Data'));
      const parent = (await library(p)).categories.find((c) => c.name === 'Data').id;
      await dialog(p).locator('summary').filter({ hasText: 'Data (0)' }).click({ button: 'right' });
      await button(p, 'New subcategory').click();
      assert.equal(
        await dialog(p).getByRole('combobox', { name: 'Parent cable category' }).inputValue(),
        parent,
      );
      await dialog(p).getByRole('textbox', { name: 'Category name', exact: true }).fill('Signal');
      await button(p, 'Save cable category').click();
      await until(async () => (await library(p)).categories.some((c) => c.name === 'Signal'));
      const child = (await library(p)).categories.find((c) => c.name === 'Signal').id;
      await button(p, 'New cable type').click();
      await dialog(p)
        .getByRole('textbox', { name: 'Cable type name', exact: true })
        .fill('Shielded data cable');
      await dialog(p).getByRole('textbox', { name: 'Number of cores', exact: true }).fill('4');
      const construction = p.getByRole('dialog', { name: 'Cable Construction Editor' });
      const editConstruction = () => button(p, 'Edit construction').click();
      await editConstruction();
      await construction.getByLabel('Construction preset').selectOption('Triaxial');
      await construction
        .getByRole('group', { name: 'Cross-section', exact: true })
        .getByRole('button', { name: 'Outer screen', exact: true })
        .click({ position: { x: 4, y: 95 }, force: true });
      await construction.getByRole('button', { name: 'Cancel', exact: true }).click();
      assert.equal(await dialog(p).getByLabel('Number of cores').inputValue(), '4');
      await editConstruction();
      const cutaway = construction.getByRole('group', { name: 'Longitudinal cutaway' });
      await construction
        .locator('.construction-tree')
        .getByRole('button', { name: 'Core 1', exact: true })
        .click();
      await construction.getByLabel('Internal core reference', { exact: true }).fill('01');
      await construction.getByLabel('Base colour', { exact: true }).click();
      await construction.getByRole('button', { name: 'Blue', exact: true }).click();
      await construction.getByLabel('Stripe colour', { exact: true }).click();
      await construction.getByRole('button', { name: 'Black', exact: true }).click();
      assert.equal(
        await cutaway
          .getByRole('button', { name: 'Core 1', exact: true })
          .getAttribute('aria-pressed'),
        'true',
      );
      assert.equal(await cutaway.locator('pattern').count(), 1);
      await construction.getByLabel('Add construction element').selectOption('fibre');
      await construction.getByLabel('Fibre grade', { exact: true }).fill('OS2');
      assert.equal(await construction.getByLabel('Nearest AWG').count(), 0);
      await construction.getByLabel('View layout').selectOption('Schedule');
      assert.equal(await construction.getByRole('cell', { name: 'Optical fibre' }).count(), 1);
      assert.equal(await construction.getByRole('button', { name: 'Number cores' }).count(), 1);
      await construction.getByLabel('View layout').selectOption('Stacked');
      await construction.getByRole('button', { name: 'Apply construction' }).click();
      await dialog(p)
        .getByRole('combobox', { name: 'Cable category', exact: true })
        .selectOption(child);
      const tags = dialog(p).getByRole('combobox', { name: 'Tags', exact: true });
      for (const tag of ['data', 'flexible', 'DATA']) {
        await tags.fill(tag);
        await tags.press('Enter');
      }
      assert.equal(await dialog(p).locator('.catalogue-tag-pill').count(), 2);
      await dialog(p)
        .getByRole('textbox', { name: 'Description', exact: true })
        .fill('Twisted pair signal cable');
      const section = (name) =>
        dialog(p).getByText(name, { exact: true }).filter({ visible: true });
      await section('Construction and ratings').click();
      const field = (name) => dialog(p).getByLabel(name, { exact: true });
      await field('Insulation material').fill('PVC');
      await field('Fire classification').fill('Vendor test F-17');
      await field('Conductor material').fill('Copper');
      await field('Nearest AWG').selectOption('14');
      assert.match(await field('Area per core (mm²)').inputValue(), /^2\.08/);
      await field('Area per core (mm²)').fill('2.5');
      assert.equal(await field('Nearest AWG').inputValue(), '13');
      await field('Show B2 reference current').check();
      await dialog(p)
        .getByText(/^20 A per loaded conductor/)
        .waitFor();
      await field('Insulation material').fill('XLPE');
      await dialog(p)
        .getByText(/^26 A per loaded conductor/)
        .waitFor();
      await field('Insulation material').fill('Silicone');
      await dialog(p)
        .getByText(/^No tabulated match/)
        .waitFor();
      await section('Mechanical').click();
      await field('Outer diameter (mm)').fill('6.90');
      await field('Minimum installation bend radius (mm)').fill('35');
      await field('Minimum continuous-flex bend radius (mm)').fill('70');
      await section('Signal performance').click();
      await field('Characteristic impedance (Ω)').fill('75');
      await field('Attenuation (dB/100 m)').fill('18.20');
      await button(p, 'Save cable to library').click();
      await until(async () =>
        (await dialog(p).getByRole('alert').textContent()).includes('measurement frequency'),
      );
      assert.equal((await library(p)).revisions.length, 0);
      await field('Measurement frequency (MHz)').fill('1500');
      await section('Schematic appearance').click();
      await field('Cable class').fill('SDI / Video');
      const colour = field('Class colour (workspace)');
      assert.equal(await colour.inputValue(), '#74409c');
      await colour.evaluate((picker) => {
        picker.value = '#125599';
      });
      await colour.dispatchEvent('change');
      await field('Cable class').fill('Data');
      assert.equal(await colour.inputValue(), '#176cb0');
      await field('Cable class').fill('SDI / Video');
      assert.equal(await colour.inputValue(), '#125599');
      await button(p, 'Reset class colour').click();
      assert.equal(await colour.inputValue(), '#74409c');
      await section('Factory terminations').click();
      await field('Factory end A').fill('BNC plug');
      await button(p, 'Add property category').click();
      await field('Property category name').fill('Mechanical');
      await button(p, 'Add property').click();
      await dialog(p)
        .getByRole('textbox', { name: 'Property 1 label', exact: true })
        .fill('Jacket material');
      await dialog(p).getByRole('textbox', { name: 'Property 1 value', exact: true }).fill('PUR');
      await field('Property 1 category').selectOption({ label: 'Mechanical' });
      await dialog(p)
        .getByLabel('Attach cable photos', { exact: true })
        .setInputFiles(resolve(root, 'apps/desktop/tests/fixtures/picture.png'));
      await dialog(p).locator('.cable-photo img').waitFor();
      await save(p);
      const first = await library(p);
      const selectedKey = await dialog(p)
        .getByRole('combobox', { name: 'Cable revision', exact: true })
        .inputValue();
      const type = first.revisions.find((r) => r.key === selectedKey);
      assert.equal(type.cores, '5');
      assert.equal(type.layers.find((layer) => layer.kind === 'fibre').fields.grade, 'OS2');
      assert.deepEqual(type.core_layout['1'].colours, ['Blue', 'Black']);
      assert.deepEqual(type.tags, ['data', 'flexible']);
      await button(p, 'New cable type').click();
      await until(
        async () =>
          (await dialog(p)
            .getByRole('textbox', { name: 'Cable type name', exact: true })
            .inputValue()) === '',
      );
      await tags.fill('lex');
      const suggestion = dialog(p).getByRole('option', { name: 'flexible', exact: true });
      await suggestion.waitFor();
      await tags.press('ArrowDown');
      await tags.press('Enter');
      const removeTag = button(p, 'Remove tag flexible');
      await removeTag.locator('..').hover();
      assert.equal(await removeTag.evaluate((el) => getComputedStyle(el).opacity), '1');
      await removeTag.click();
      assert.equal(await removeTag.count(), 0);
      await tags.fill('dat');
      await dialog(p).getByRole('option', { name: 'data', exact: true }).click();
      await button(p, 'Remove tag data').waitFor();
      await button(p, 'Revert library fields').click();
      await dialog(p).getByRole('button', { name: 'Shielded data cable', exact: true }).click();
      await button(p, 'Remove tag flexible').waitFor();
      assert.deepEqual(type.groups, [
        { name: 'Mechanical', properties: [{ label: 'Jacket material', value: 'PUR' }] },
      ]);
      assert.equal(type.attributes.area_mm2, '2.5');
      assert.equal(type.attributes.fire_rating, 'Vendor test F-17');
      assert.equal(type.photos.length, 1);
      assert.deepEqual((await snapshot(p)).revision, before.revision);
      assert.deepEqual((await snapshot(p)).scene, before.scene);
      await dialog(p)
        .getByRole('textbox', { name: 'Search cable library', exact: true })
        .fill('jacket pur flexible');
      assert.equal(await dialog(p).locator('.cable-library-table tr[data-cable-key]').count(), 1);
      await editConstruction();
      await construction.getByLabel('Construction preset').selectOption('Triaxial');
      await construction.getByRole('button', { name: 'Apply construction' }).click();
      await button(p, 'New cable revision').click();
      await until(async () => (await library(p)).revisions.length === 2);
      assert.equal((await library(p)).revisions.length, 2);
      await dialog(p)
        .getByRole('combobox', { name: 'Cable revision', exact: true })
        .selectOption(type.key);
      assert.equal(
        await dialog(p).getByRole('textbox', { name: 'Number of cores', exact: true }).inputValue(),
        '5',
      );
      await button(p, 'Create cable from type…').click();
      await dialog(p).waitFor({ state: 'hidden' });
      const form = p.getByRole('dialog', { name: 'Cables and cores', exact: true });
      await form.waitFor();
      assert.equal(
        await form.getByRole('textbox', { name: 'Cable designation', exact: true }).inputValue(),
        'Shielded data cable',
      );
      assert.equal(
        await form.getByRole('textbox', { name: 'New spare cores', exact: true }).inputValue(),
        '4',
      );
      await form.getByText('Core cross-section', { exact: true }).click();
      assert.equal(
        await form.getByLabel('Internal core reference', { exact: true }).inputValue(),
        '01',
      );
      await form.getByLabel('Internal core reference', { exact: true }).fill('C1');
      const ends = await form
        .getByRole('combobox', { name: 'Cable end A', exact: true })
        .locator('option')
        .evaluateAll((rows) => rows.map((r) => r.value).filter(Boolean));
      await form.getByRole('combobox', { name: 'Cable end A', exact: true }).selectOption(ends[0]);
      await form.getByRole('combobox', { name: 'Cable end B', exact: true }).selectOption(ends[1]);
      await form.getByRole('button', { name: 'Apply cable changes', exact: true }).click();
      await form.waitFor({ state: 'hidden' });
      const count = (s) => s.objects.filter((r) => r.target.kind === 'conductor').length;
      await until(async () => count(await snapshot(p)) === count(before) + 4);
      await p.getByRole('button', { name: 'Undo', exact: true }).first().click();
      await until(async () => count(await snapshot(p)) === count(before));
      assert.deepEqual((await snapshot(p)).scene, before.scene);
      await open(p);
      await button(p, 'Reload cable library').click();
      await until(async () => (await dialog(p).locator('.cable-photo img').count()) === 1);
      assert.equal(await field('Outer diameter (mm)').inputValue(), '6.90');
      assert.equal(await field('Minimum installation bend radius (mm)').inputValue(), '35');
      assert.equal(await field('Minimum continuous-flex bend radius (mm)').inputValue(), '70');
      assert.equal(await field('Characteristic impedance (Ω)').inputValue(), '75');
      assert.equal(await field('Attenuation (dB/100 m)').inputValue(), '18.20');
      assert.equal(await field('Measurement frequency (MHz)').inputValue(), '1500');
      const box = await dialog(p).boundingBox();
      assert.ok(box.width <= p.viewportSize().width && box.height <= p.viewportSize().height);
      await p.screenshot({ path: resolve(root, 'target/ui/cable-library.png') });
      await button(p, 'Close cable library').click();
      assert.equal(await workbench.evaluate((node) => node.inert), false);
      assert.deepEqual(p.errors, []);
      // Library bodies retain the photo independently of the source image path.
      const text = JSON.parse(await readFile(resolve(project(), '../cables.json'), 'utf8'));
      assert.equal(Object.keys(text.assets).length, 1);
      assert.equal(text.revisions.length, 2);
      for (const revision of text.revisions) {
        assert.equal(revision.attributes.attenuation_db_per_100m, '18.20');
        assert.equal(revision.attributes.attenuation_frequency_mhz, '1500');
      }
      await open(p);
      const header = dialog(p).getByRole('columnheader').first().getByRole('button');
      await header.click({ button: 'right' });
      await dialog(p).getByRole('checkbox', { name: 'Description', exact: true }).click();
      const descriptionHeader = dialog(p)
        .getByRole('columnheader')
        .getByRole('button', { name: 'Description', exact: true });
      const headerCell = descriptionHeader.locator('..');
      const headerBounds = await headerCell.boundingBox();
      await headerCell.click({ position: { x: 2, y: 2 } });
      const searchBox = headerCell.getByRole('searchbox');
      assert.equal(await searchBox.evaluate((el) => el === document.activeElement), true);
      const overlay = await searchBox.boundingBox();
      assert.ok(
        overlay.y >= headerBounds.y &&
          overlay.y + overlay.height <= headerBounds.y + headerBounds.height,
      );
      assert.deepEqual(await headerCell.boundingBox(), headerBounds);
      const filter = dialog(p).getByRole('searchbox', { name: 'Filter Description' });
      await p.keyboard.type('nonmatching');
      assert.equal(await dialog(p).locator('tbody tr').count(), 0);
      await filter.fill('twisted');
      assert.equal(await dialog(p).locator('tbody tr').count(), 1);
      await dialog(p).getByRole('button', { name: 'Cores', exact: true }).click();
      await dialog(p).getByRole('searchbox', { name: 'Filter Cores', exact: true }).fill('999');
      assert.equal(await dialog(p).locator('tbody tr').count(), 0);
      assert.equal(
        await dialog(p)
          .getByRole('group', { name: 'Column filters', exact: true })
          .getByRole('button')
          .count(),
        2,
      );
      await dialog(p).getByRole('button', { name: 'Clear Cores filter', exact: true }).click();
      assert.equal(await dialog(p).locator('tbody tr').count(), 1);
      assert.equal(await filter.inputValue(), 'twisted');
      const filteredRow = dialog(p).locator('.cable-library-table tbody tr');
      const coresCell = filteredRow.getByRole('cell').nth(1);
      await coresCell.click({ position: { x: 2, y: 2 } });
      assert.equal(await coresCell.evaluate((cell) => cell.classList.contains('selected')), true);
      assert.equal(await dialog(p).locator('.cable-library-table td.selected').count(), 1);
      await filter.press('Escape');
      await field('Description').fill('Measured on site');
      await save(p);
      const revisions = dialog(p).getByRole('combobox', { name: 'Cable revision' });
      assert.equal(await revisions.locator('option').count(), 2);
      assert.equal((await library(p)).revisions.length, 2);
      assert.equal(await dialog(p).locator('tr[data-cable-key]').count(), 1);
      await revisions.selectOption(type.key);
      assert.equal(
        await dialog(p).locator('tr[data-cable-key]').getAttribute('data-cable-key'),
        type.key,
      );
      assert.notEqual(await field('Description').inputValue(), 'Measured on site');
      const result = dialog(p).locator('tr[data-cable-key] button').first();
      await result.press('Shift+F10');
      const actions = p.getByRole('dialog', { name: 'Cable type actions' });
      await actions.getByRole('button', { name: 'Duplicate cable type' }).waitFor();
      await p.keyboard.press('Escape');
      assert.ok(await result.evaluate((b) => b === document.activeElement));
      await result.click({ button: 'right' });
      await actions.getByRole('button', { name: 'Duplicate cable type' }).click();
      await field('Cable type name').fill('Larger conductor');
      await field('Area per core (mm²)').fill('4');
      await save(p);
      const records = (await library(p)).revisions;
      const copy = records.find((r) => r.name === 'Larger conductor');
      assert.equal(copy.number, '1');
      assert.equal(copy.sequence, '1');
      assert.notEqual(copy.definition, type.definition);
      assert.equal(copy.attributes.area_mm2, '4');
      assert.deepEqual(copy.photos, type.photos);
      assert.ok(
        records
          .filter((r) => r.definition === type.definition)
          .every((r) => r.attributes.area_mm2 === '2.5'),
      );
    } finally {
      await p.close();
    }
  });
}
