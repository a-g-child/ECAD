/** Reusable manufacturer publication, immutable revisions and undoable project imports. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { resolve } from 'node:path';
export function registerManufacturerLibrary({ page, until, project, root }) {
  const library = (p) => p.getByRole('main', { name: 'Manufacturer parts library', exact: true });
  const button = (p, name) => library(p).getByRole('button', { name, exact: true });
  const tree = (p) =>
    library(p).getByRole('tree', { name: 'Manufacturer part categories', exact: true });
  const node = (p, name) => tree(p).getByRole('treeitem', { name, exact: true });
  const field = (p, name) => library(p).getByLabel(name, { exact: true });
  const open = async (p) => {
    await p.getByRole('tab', { name: 'Library', exact: true }).click();
    await p
      .getByRole('tabpanel', { name: 'Library', exact: true })
      .getByRole('button', { name: 'Manufacturer parts library', exact: true })
      .click();
    await library(p).waitFor();
  };
  test('manufacturer library publishes immutable revisions, imports explicitly and preserves library through project undo', async () => {
    const p = await page();
    try {
      await open(p);
      await button(p, 'New manufacturer part').click();
      await field(p, 'Manufacturer').fill('Fictional catalogue maker');
      await field(p, 'Order code').fill('001-CATALOGUE');
      await field(p, 'Declaration source').fill('Local fictional declaration');
      await library(p).getByText('Compatibility declarations (optional)', { exact: true }).click();
      await button(p, 'Add part contact').click();
      await field(p, 'Part contact 1 identifier').fill('01');
      await field(p, 'Part contact 1 supports Signal').check();
      await field(p, 'Part contact 1 maximum voltage (mV)').fill('18446744073709551615');
      await button(p, 'Publish part revision').click();
      await until(async () => await button(p, 'New part revision').isEnabled());
      assert.equal(await field(p, 'Manufacturer').isDisabled(), true);
      await button(p, 'New part revision').click();
      await field(p, 'Order code').fill('002-CATALOGUE');
      await button(p, 'Publish part revision').click();
      await until(async () => await button(p, 'New part revision').isEnabled());
      assert.match(await library(p).innerText(), /Revision 2/);
      await p.screenshot({ path: resolve(root, 'target/ui/manufacturer-library.png') });
      await field(p, 'Search manufacturer parts').fill('001-CATALOGUE');
      await button(p, 'Fictional catalogue maker 001-CATALOGUE').click();
      assert.equal(await field(p, 'Order code').inputValue(), '001-CATALOGUE');
      assert.equal(
        await field(p, 'Part contact 1 maximum voltage (mV)').inputValue(),
        '18446744073709551615',
      );
      await button(p, 'Add part to project').click();
      await library(p).waitFor({ state: 'hidden' });
      await p.getByRole('button', { name: 'Save project', exact: true }).click();
      await until(async () =>
        JSON.parse(await readFile(project(), 'utf8')).manufacturer_parts?.sources.some(
          (s) => s.order_code === '001-CATALOGUE',
        ),
      );
      const saved = JSON.parse(await readFile(project(), 'utf8'));
      assert.equal(saved.manufacturer_parts.devices.length, 0);
      await p.locator('.quick-access [data-action="document.undo"]').click();
      await open(p);
      await field(p, 'Search manufacturer parts').fill('CATALOGUE');
      assert.equal(await button(p, 'Fictional catalogue maker 001-CATALOGUE').count(), 0);
      assert.equal(await button(p, 'Fictional catalogue maker 002-CATALOGUE').count(), 1);
      await button(p, 'Fictional catalogue maker 002-CATALOGUE').click();
      assert.equal(await field(p, 'Manufacturer part revision').locator('option').count(), 2);
      await field(p, 'Manufacturer part revision').selectOption({
        label: 'Revision 1 · 001-CATALOGUE',
      });
      await button(p, 'Fictional catalogue maker 001-CATALOGUE').click();
      await button(p, 'Remove or restore part').click();
      await until(
        async () => (await button(p, 'Fictional catalogue maker 001-CATALOGUE').count()) === 0,
      );
      await node(p, 'Removed parts').click();
      await button(p, 'Fictional catalogue maker 001-CATALOGUE').click();
      await button(p, 'Remove or restore part').click();
      await until(
        async () => (await button(p, 'Fictional catalogue maker 001-CATALOGUE').count()) === 0,
      );
      await button(p, 'Close manufacturer parts library').click();
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
    }
  });
  test('manufacturer library protects unfinished input, rejects invalid publication and recovers pending fields after reload', async () => {
    const p = await page();
    try {
      await open(p);
      await button(p, 'New manufacturer part').click();
      await field(p, 'Manufacturer').fill('Unfinished catalogue declaration');
      await button(p, 'Publish part revision').click();
      await until(async () => (await library(p).getByRole('alert').textContent()).length > 0);
      assert.equal(await field(p, 'Manufacturer').inputValue(), 'Unfinished catalogue declaration');
      assert.equal(await button(p, 'Close manufacturer parts library').isDisabled(), true);
      await field(p, 'Manufacturer').evaluate((input) =>
        input.dispatchEvent(new CompositionEvent('compositionstart', { bubbles: true })),
      );
      assert.equal(await field(p, 'Manufacturer').isDisabled(), false);
      assert.equal(await button(p, 'Publish part revision').isDisabled(), true);
      await field(p, 'Manufacturer').evaluate((input) =>
        input.dispatchEvent(new CompositionEvent('compositionend', { bubbles: true })),
      );
      await p.reload();
      await library(p).waitFor();
      assert.match(await library(p).innerText(), /interrupted/);
      await button(p, 'Revert part fields').click();
      await until(async () => await button(p, 'Close manufacturer parts library').isEnabled());
      await button(p, 'Close manufacturer parts library').click();
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
    }
  });
  test('manufacturer library explains missing fields and saves searchable series with portable reference pictures', async () => {
    const p = await page();
    try {
      await open(p);
      await button(p, 'New manufacturer part').click();
      assert.equal(await field(p, 'Declaration source').inputValue(), 'Manual entry');
      await field(p, 'Manufacturer').fill('Reference test maker');
      await field(p, 'Part description').fill('Three contact connector');
      await field(p, 'Part classification').selectOption('connector');
      await library(p).getByText('Compatibility declarations (optional)', { exact: true }).click();
      await field(p, 'Part interface declared').check();
      await button(p, 'Publish part revision').click();
      assert.match(await library(p).getByRole('alert').innerText(), /order code.*part number/i);
      assert.equal(await field(p, 'Order code').getAttribute('aria-invalid'), 'true');
      assert.equal(
        await field(p, 'Order code').evaluate((input) => input === document.activeElement),
        true,
      );
      await field(p, 'Order code').fill('REFERENCE-ONE');
      await button(p, 'Publish part revision').click();
      assert.match(await library(p).getByRole('alert').innerText(), /interface family/i);
      await field(p, 'Part interface family').fill('Example family');
      await button(p, 'Publish part revision').click();
      assert.match(await library(p).getByRole('alert').innerText(), /interface keying/i);
      // Unknown interface details are explicitly omitted rather than invented to permit saving.
      await field(p, 'Part interface declared').uncheck();
      assert.equal(await field(p, 'Part interface family').isVisible(), false);
      await field(p, 'Series').fill('Reference series A');
      await field(p, 'Part reference picture').setInputFiles(
        resolve(root, 'apps/desktop/tests/fixtures/picture.png'),
      );
      await until(async () => await button(p, 'Publish part revision').isEnabled());
      const image = library(p).getByRole('img', { name: 'Part reference picture', exact: true });
      await until(async () => await image.evaluate((img) => img.complete && img.naturalWidth > 0));
      const original = await image.getAttribute('src');
      await field(p, 'Part reference picture').setInputFiles({
        name: 'broken.png',
        mimeType: 'image/png',
        buffer: Buffer.from('broken image'),
      });
      await until(async () => (await library(p).getByRole('alert').innerText()).length > 0);
      assert.equal(await image.getAttribute('src'), original);
      await button(p, 'Publish part revision').click();
      await until(async () => await button(p, 'New part revision').isEnabled());
      assert.equal(await field(p, 'Series').isDisabled(), true);
      await button(p, 'New part revision').click();
      await field(p, 'Order code').fill('REFERENCE-TWO');
      await field(p, 'Series').fill('Reference series B');
      await button(p, 'Remove part picture').click();
      assert.equal(await image.isVisible(), false);
      await button(p, 'Publish part revision').click();
      await until(async () => await button(p, 'New part revision').isEnabled());
      await node(p, 'Connectors').click();
      await node(p, 'Reference test maker').click();
      await node(p, 'Reference series A').click();
      assert.equal(await button(p, 'Reference test maker REFERENCE-TWO').count(), 0);
      await button(p, 'Reference test maker REFERENCE-ONE').click();
      assert.equal(await image.getAttribute('src'), original);
      await p.setViewportSize({ width: 960, height: 640 });
      assert.ok((await field(p, 'Series').boundingBox()).width >= 160);
      assert.ok((await field(p, 'Manufacturer').boundingBox()).width >= 160);
      assert.equal(await library(p).evaluate((node) => node.scrollWidth > node.clientWidth), false);
      await p.screenshot({ path: resolve(root, 'target/ui/manufacturer-reference-picture.png') });
      await button(p, 'Close manufacturer parts library').click();
      await p.reload();
      await open(p);
      await field(p, 'Search manufacturer parts').fill('Reference series A');
      await button(p, 'Reference test maker REFERENCE-ONE').click();
      assert.equal(await field(p, 'Series').inputValue(), 'Reference series A');
      assert.equal(await image.getAttribute('src'), original);
      await button(p, 'Close manufacturer parts library').click();
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
    }
  });
  test('manufacturer library edits existing parts with collapsible properties and compact picture controls', async () => {
    const p = await page();
    try {
      await open(p);
      await button(p, 'New manufacturer part').click();
      const properties = library(p)
        .locator('details')
        .filter({ has: p.locator('summary', { hasText: /^Properties$/ }) })
        .first();
      const picture = library(p).getByRole('group', { name: 'Reference picture', exact: true });
      const placeholder = (label) =>
        picture.getByText(label + ' — no reference picture', { exact: true });
      assert.equal(await placeholder('Device').isVisible(), true);
      const pictureBox = await picture.boundingBox();
      assert.ok(pictureBox.y + pictureBox.height <= (await properties.boundingBox()).y);
      const uploadBox = await button(p, 'Add part picture').boundingBox();
      assert.ok(uploadBox.x >= pictureBox.x && uploadBox.y >= pictureBox.y);
      assert.ok(uploadBox.x + uploadBox.width <= pictureBox.x + pictureBox.width);
      assert.ok(uploadBox.width <= 48);
      await properties.locator(':scope > summary').click();
      assert.equal(await field(p, 'Manufacturer').isVisible(), false);
      assert.equal(await picture.isVisible(), true);
      await button(p, 'Publish part revision').click();
      assert.equal(await field(p, 'Manufacturer').isVisible(), true);
      await field(p, 'Manufacturer').fill('Editable reference maker');
      await field(p, 'Order code').fill('EDITABLE-ONE');
      await field(p, 'Part classification').selectOption('connector');
      assert.equal(await placeholder('Connector').isVisible(), true);
      await field(p, 'Number of connections').fill('invalid');
      await properties.locator(':scope > summary').click();
      await button(p, 'Publish part revision').click();
      assert.match(await library(p).getByRole('alert').innerText(), /whole number of connections/);
      assert.equal(
        await field(p, 'Number of connections').evaluate(
          (input) => input === document.activeElement,
        ),
        true,
      );
      await field(p, 'Number of connections').fill('2');
      await button(p, 'Publish part revision').click();
      await until(async () => await button(p, 'Edit manufacturer part').isEnabled());
      assert.equal(await button(p, 'Add part picture').isDisabled(), true);
      await properties.locator(':scope > summary').click();
      await button(p, 'Edit manufacturer part').click();
      assert.equal(await field(p, 'Order code').inputValue(), 'EDITABLE-ONE');
      assert.equal(await field(p, 'Manufacturer part revision').isDisabled(), true);
      await field(p, 'Order code').fill('EDITABLE-TWO');
      const chooser = p.waitForEvent('filechooser');
      await button(p, 'Add part picture').click();
      await (await chooser).setFiles(resolve(root, 'apps/desktop/tests/fixtures/picture.png'));
      await until(async () => await button(p, 'Publish part revision').isEnabled());
      const image = picture.getByRole('img', { name: 'Part reference picture', exact: true });
      await until(async () => await image.evaluate((img) => img.complete && img.naturalWidth > 0));
      assert.equal(await button(p, 'Replace part picture').isVisible(), true);
      await button(p, 'Publish part revision').click();
      await until(async () => await button(p, 'Edit manufacturer part').isEnabled());
      await field(p, 'Search manufacturer parts').fill('EDITABLE-');
      assert.equal(await library(p).locator('tr[data-part-key]').count(), 1);
      await field(p, 'Manufacturer part revision').selectOption({
        label: 'Revision 1 · EDITABLE-ONE',
      });
      assert.equal(await placeholder('Connector').isVisible(), true);
      await button(p, 'Thumbnail view').click();
      assert.equal(
        await library(p)
          .getByRole('group', { name: 'Manufacturer part previews', exact: true })
          .getByRole('button')
          .count(),
        1,
      );
      await field(p, 'Manufacturer part revision').selectOption({
        label: 'Revision 2 · EDITABLE-TWO',
      });
      assert.equal(await image.isVisible(), true);
      await button(p, 'Edit manufacturer part').click();
      await button(p, 'Remove part picture').click();
      assert.equal(await image.isVisible(), false);
      await button(p, 'Revert part fields').click();
      await until(async () => await button(p, 'Edit manufacturer part').isEnabled());
      assert.equal(await image.isVisible(), true);
      await properties.locator(':scope > summary').click();
      await p.setViewportSize({ width: 960, height: 640 });
      await p.screenshot({ path: resolve(root, 'target/ui/manufacturer-picture-first.png') });
      await button(p, 'Close manufacturer parts library').click();
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
    }
  });
  test('manufacturer library thumbnail grid shares search selection and guarded editing with its list', async () => {
    const p = await page();
    try {
      await open(p);
      await button(p, 'New manufacturer part').click();
      await field(p, 'Manufacturer').fill('Preview grid maker');
      await field(p, 'Series').fill('Preview family');
      await field(p, 'Model').fill('Preview model one');
      await field(p, 'Internal part number').fill('GRID-INTERNAL-ONE');
      await field(p, 'Order code').fill('GRID-PREVIEW-ONE');
      await field(p, 'Part reference picture').setInputFiles(
        resolve(root, 'apps/desktop/tests/fixtures/picture.png'),
      );
      await until(async () => await button(p, 'Publish part revision').isEnabled());
      await button(p, 'Publish part revision').click();
      await until(async () => await button(p, 'Edit manufacturer part').isEnabled());
      await button(p, 'Duplicate part').click();
      await field(p, 'Order code').fill('GRID-PREVIEW-TWO');
      await field(p, 'Model').fill('Preview model two');
      await field(p, 'Internal part number').fill('GRID-INTERNAL-TWO');
      await field(p, 'Part classification').selectOption('connector');
      await button(p, 'Remove part picture').click();
      await button(p, 'Publish part revision').click();
      await until(async () => await button(p, 'Edit manufacturer part').isEnabled());
      await field(p, 'Search manufacturer parts').fill('GRID-PREVIEW-');
      await button(p, 'Thumbnail view').click();
      const previews = library(p).getByRole('group', {
        name: 'Manufacturer part previews',
        exact: true,
      });
      const first = previews.getByRole('button', {
        name: 'Preview grid maker GRID-PREVIEW-ONE',
        exact: true,
      });
      const second = previews.getByRole('button', {
        name: 'Preview grid maker GRID-PREVIEW-TWO',
        exact: true,
      });
      assert.equal(await previews.getByRole('button').count(), 2);
      await until(
        async () =>
          await first.locator('img').evaluate((img) => img.complete && img.naturalWidth > 0),
      );
      assert.equal(await second.locator('svg[data-icon="pinPoint"]').count(), 1);
      assert.match(await first.innerText(), /Preview family.*Preview model one/);
      assert.match(await second.innerText(), /Revision 1/);
      await first.click();
      assert.equal(await first.getAttribute('aria-pressed'), 'true');
      assert.equal(await field(p, 'Order code').inputValue(), 'GRID-PREVIEW-ONE');
      await first.press('End');
      assert.equal(await second.getAttribute('aria-pressed'), 'true');
      assert.equal(await field(p, 'Order code').inputValue(), 'GRID-PREVIEW-TWO');
      await field(p, 'Search manufacturer parts').fill('GRID-INTERNAL-ONE');
      assert.equal(await previews.getByRole('button').count(), 1);
      await field(p, 'Search manufacturer parts').fill('no matching grid part');
      assert.equal(await previews.getByRole('button').count(), 0);
      assert.match(await library(p).innerText(), /No parts match/);
      await field(p, 'Search manufacturer parts').fill('GRID-PREVIEW-');
      await node(p, 'Devices').click();
      assert.equal(await previews.getByRole('button').count(), 1);
      await node(p, 'All parts').click();
      await button(p, 'List view').click();
      const table = library(p).getByRole('table', { name: 'Manufacturer parts', exact: true });
      assert.equal(await table.isVisible(), true);
      assert.equal(
        await table
          .getByRole('button', { name: 'Preview grid maker GRID-PREVIEW-TWO', exact: true })
          .getAttribute('aria-pressed'),
        'true',
      );
      await button(p, 'Thumbnail view').click();
      await button(p, 'Edit manufacturer part').click();
      assert.equal(await first.isDisabled(), true);
      await button(p, 'List view').click();
      assert.equal(
        await table
          .getByRole('button', { name: 'Preview grid maker GRID-PREVIEW-ONE', exact: true })
          .isDisabled(),
        true,
      );
      await button(p, 'Revert part fields').click();
      await until(async () => await button(p, 'Edit manufacturer part').isEnabled());
      await button(p, 'Thumbnail view').click();
      await p.screenshot({ path: resolve(root, 'target/ui/manufacturer-preview-grid.png') });
      await p.setViewportSize({ width: 960, height: 640 });
      assert.equal(await button(p, 'Thumbnail view').isVisible(), true);
      assert.equal(await library(p).evaluate((node) => node.scrollWidth > node.clientWidth), false);
      assert.equal(await previews.evaluate((node) => node.scrollWidth > node.clientWidth), false);
      await p.screenshot({
        path: resolve(root, 'target/ui/manufacturer-preview-grid-compact.png'),
      });
      await button(p, 'Close manufacturer parts library').click();
      await p.reload();
      await open(p);
      assert.equal(await button(p, 'Thumbnail view').getAttribute('aria-pressed'), 'true');
      await field(p, 'Search manufacturer parts').fill('Preview model two');
      assert.equal(await previews.getByRole('button').count(), 1);
      await second.click();
      assert.equal(await field(p, 'Order code').inputValue(), 'GRID-PREVIEW-TWO');
      await button(p, 'Close manufacturer parts library').click();
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
    }
  });
  test('manufacturer catalogue shares configurable columns and retains sourcing connections and fixed representation references', async () => {
    const p = await page();
    try {
      await open(p);
      await button(p, 'New manufacturer part').click();
      const identity = library(p).getByRole('group', {
        name: 'Manufacturer and model',
        exact: true,
      });
      await identity.getByLabel('Manufacturer', { exact: true }).fill('Structured maker');
      await identity.getByLabel('Series', { exact: true }).fill('Family A');
      await identity.getByLabel('Model', { exact: true }).fill('Model X');
      await identity.getByLabel('Order code', { exact: true }).fill('CATALOGUE-STRUCTURED');
      await field(p, 'Internal part number').fill('000123');
      await field(p, 'Internal part details').fill('Organisation reference');
      await button(p, 'Add datasheet').click();
      await field(p, 'Datasheet 1 link').fill('https://example.invalid/data.pdf');
      await button(p, 'Add supplier').click();
      await field(p, 'Supplier 1 name').fill('Example supplier');
      await field(p, 'Supplier 1 part number').fill('000456');
      await field(p, 'Supplier 1 details').fill('Supplier reference');
      await field(p, 'Number of connections').fill('2');
      await field(p, 'Connection 1 details').fill('24V');
      await field(p, 'Connection 2 reference').fill('A2');
      await field(p, 'Connection 2 details').fill('Return');
      await field(p, 'Number of connections').fill('1');
      await field(p, 'Number of connections').fill('2');
      assert.equal(await field(p, 'Connection 2 reference').inputValue(), 'A2');
      await button(p, 'Add representation').click();
      await field(p, 'Representation 1 kind').selectOption('drawing_2d');
      await field(p, 'Representation 1 label').fill('Fixed outline');
      await field(p, 'Representation 1 link').fill('cad/outline.dxf');
      await button(p, 'Add representation').click();
      await field(p, 'Representation 2 kind').selectOption('model_3d');
      await field(p, 'Representation 2 label').fill('Body');
      await field(p, 'Representation 2 link').fill('models/body.step');
      await until(async () => (await field(p, 'Symbol reference').locator('option').count()) > 1);
      const value = await field(p, 'Symbol reference')
        .locator('option')
        .nth(1)
        .getAttribute('value');
      await field(p, 'Symbol reference').selectOption(value);
      await button(p, 'Publish part revision').click();
      await until(async () => await button(p, 'New part revision').isEnabled());
      await field(p, 'Search manufacturer parts').fill('000123');
      await button(p, 'Structured maker CATALOGUE-STRUCTURED').click();
      const table = library(p).getByRole('table', { name: 'Manufacturer parts', exact: true });
      assert.deepEqual(await table.locator('thead th button[data-sort-column]').allTextContents(), [
        'Manufacturer',
        'Series',
        'Model',
        'Part number',
        'Connections',
        'Revision',
      ]);
      const columns = () => p.getByRole('group', { name: 'Visible columns', exact: true });
      await button(p, 'Choose visible columns').click();
      await columns().getByRole('checkbox', { name: 'Series', exact: true }).click();
      await button(p, 'Choose visible columns').click();
      await columns().getByRole('checkbox', { name: 'Internal part number', exact: true }).click();
      assert.equal(
        await table.getByRole('columnheader', { name: 'Series', exact: true }).count(),
        0,
      );
      await button(p, 'Close manufacturer parts library').click();
      await p.reload();
      await open(p);
      await field(p, 'Search manufacturer parts').fill('000123');
      await button(p, 'Structured maker CATALOGUE-STRUCTURED').click();
      assert.equal(
        await table.getByRole('columnheader', { name: 'Series', exact: true }).count(),
        0,
      );
      assert.equal(await field(p, 'Model').inputValue(), 'Model X');
      assert.equal(await field(p, 'Symbol reference').inputValue(), value);
      assert.equal(await field(p, 'Connection 1 details').inputValue(), '24V');
      assert.equal(await field(p, 'Representation 1 link').inputValue(), 'cad/outline.dxf');
      assert.equal(await field(p, 'Internal part number').inputValue(), '000123');
      assert.equal(await field(p, 'Supplier 1 part number').inputValue(), '000456');
      await p.screenshot({ path: resolve(root, 'target/ui/manufacturer-catalogue-record.png') });
      await button(p, 'Close manufacturer parts library').click();
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
    }
  });
}
