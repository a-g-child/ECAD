import { choosePlacementSymbol } from './symbol-fixture.mjs';
/** Library entry, exact context editing and detached bounds use real Rust catalogue state. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { resolve } from 'node:path';
export function registerSymbolLibraryEntry({
  page,
  until,
  project,
  replaceProject,
  baseline,
  root,
  pressAction,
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
  test('Single library entry manages saved bodies and placed-symbol context editing captures the clicked revision', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    let p;
    try {
      await replaceProject(structuredClone(baseline()));
      p = await page({ electrical: false });
      await p.getByRole('tab', { name: 'Drawing', exact: true }).click();
      for (const [name, x] of [
        ['-CONTEXT-A', '20000'],
        ['-CONTEXT-B', '90000'],
      ]) {
        await p.getByRole('button', { name: 'Place symbol', exact: true }).click();
        await choosePlacementSymbol(p);
        const d = p.getByRole('dialog', { name: 'Place symbol', exact: true });
        await d.getByRole('textbox', { name: 'Designation', exact: true }).fill(name);
        await d.getByRole('textbox', { name: 'Origin X', exact: true }).fill(x);
        await d.getByRole('textbox', { name: 'Origin Y', exact: true }).fill('30000');
        await d.getByRole('button', { name: 'Place device', exact: true }).click();
        await d.waitFor({ state: 'hidden' });
        await until(async () => (await snapshot(p)).scene.some((r) => r.label === name));
      }
      await pressAction(p, 'Save project');
      const saved = JSON.parse(await readFile(project(), 'utf8'));
      const other = structuredClone(saved.symbols.revisions[0]);
      other.reference = {
        definition: '00000000000000000000000000000151',
        revision: '00000000000000000000000000000152',
      };
      other.name = 'Distinct project connector';
      saved.symbols.revisions.push(other);
      saved.symbols.representations[1].symbol = other.reference;
      await p.close();
      p = null;
      await replaceProject(saved);
      p = await page({ electrical: false });
      const before = await snapshot(p);
      const members = before.scene.filter((r) => r.shape === 'symbol');
      await p.getByRole('tab', { name: 'Library', exact: true }).click();
      const ribbon = p.getByRole('tabpanel', { name: 'Library', exact: true });
      assert.equal(
        await ribbon
          .locator('[data-action="drawing.device.place"],[data-action="symbol.open"]')
          .count(),
        0,
      );
      assert.equal(await ribbon.locator('[data-action="library.symbols.open"]').count(), 1);
      await ribbon.getByRole('button', { name: 'Symbol library', exact: true }).click();
      const library = p.getByRole('dialog', { name: 'Symbol library', exact: true });
      await library.getByRole('button', { name: 'List view', exact: true }).waitFor();
      await library
        .getByRole('textbox', { name: 'Search symbol library', exact: true })
        .fill(other.name);
      const itemMenu = library.getByRole('dialog', { name: 'Symbol actions' });
      const treeItem = library.getByRole('treeitem', { name: other.name, exact: true });
      await treeItem.press('Shift+F10');
      await itemMenu.getByRole('button', { name: 'Add project revision to library' }).waitFor();
      await p.keyboard.press('Escape');
      assert.ok(await treeItem.evaluate((el) => el === document.activeElement));
      await library.locator('tbody tr').first().locator('td').last().click({ button: 'right' });
      await itemMenu.getByRole('button', { name: 'Edit symbol', exact: true }).click();
      await until(
        async () =>
          (await snapshot(p)).symbol_editor?.published ===
          `${other.reference.definition}:${other.reference.revision}`,
      );
      assert.equal((await snapshot(p)).symbol_editor.name, other.name);
      await p.getByRole('button', { name: 'Close symbol editor', exact: true }).click();
      await until(async () => !(await snapshot(p)).symbol_editor);
      const sheet = p.locator('[role="tab"][data-editor-key^="sheet:"]').first();
      await sheet.click();
      const a = members.find(
        (m) => m.symbol.source !== `${other.reference.definition}:${other.reference.revision}`,
      );
      const b = members.find((m) => m !== a);
      const body = (row) =>
        p.locator(`.canvas [data-object="symbol:${row.target.id}"] .symbol-bounds`);
      await body(b).click();
      const contextActions = [];
      p.on('request', (request) => {
        if (request.url().endsWith('/bridge') && request.postDataJSON()?.type === 'action')
          contextActions.push(request.postDataJSON().action);
      });
      await body(a).click({ button: 'right' });
      const menu = p.getByRole('dialog', { name: 'Symbol menu', exact: true });
      await menu.waitFor();
      await p.keyboard.press('Escape');
      await menu.waitFor({ state: 'hidden' });
      assert.equal((await snapshot(p)).symbol_editor, null);
      await body(a).click({ button: 'right' });
      await menu.getByRole('button', { name: 'Edit symbol', exact: true }).click();
      await until(async () => (await snapshot(p)).symbol_editor?.published === a.symbol.source);
      assert.deepEqual((await snapshot(p)).revision, before.revision);
      assert.deepEqual((await snapshot(p)).scene, before.scene);
      assert.equal(contextActions.includes('selection.properties'), false);
      assert.deepEqual(p.errors, []);
    } finally {
      if (p) await p.close();
      await replaceProject(original);
    }
  });
  test('Detached library layout gives searchable tree results and previews usable visible bounds', async () => {
    const p = await page({ electrical: false });
    try {
      const s = await snapshot(p);
      await p.evaluate(() => {
        const frame = document.createElement('iframe');
        frame.title = 'Detached library layout';
        frame.style.cssText = 'position:fixed;inset:0;width:100%;height:100%;z-index:1000;border:0';
        frame.srcdoc =
          '<!doctype html><html><head><link rel="stylesheet" href="/src/style.css"></head><body><div id="app" class="symbol-library-window"></div></body></html>';
        document.body.append(frame);
      });
      const iframe = p.frameLocator('iframe[title="Detached library layout"]');
      await iframe.locator('#app').waitFor();
      const frame = p.frames().find((f) => f.parentFrame());
      await frame.evaluate(async (s) => {
        const { SymbolLibraryBrowser } =
          await import('/src/editors/symbol-library/symbol-library-browser.ts');
        const context = {
          revision: s.revision,
          selection: [],
          view: s.views[0].id,
          sheet: s.sheets[0].id,
          focus: 'workspace',
        };
        const browser = new SymbolLibraryBrowser({
          context: () => context,
          apply: async () => {},
          close: () => {},
        });
        const header = document.createElement('div');
        header.className = 'pane-header';
        header.textContent = 'Symbol library';
        document.querySelector('#app').append(header, browser.root);
        await browser.open(context, s);
      }, s);
      const content = iframe.locator('.symbol-library-content');
      const bounds = await content.boundingBox();
      assert.ok(bounds.height > 400);
      assert.equal(
        await iframe.locator('#app').evaluate((e) => getComputedStyle(e).display),
        'flex',
      );
      const inspector = iframe.locator('.symbol-library-details');
      const footer = inspector.locator(':scope > .settings-actions');
      const bottom = await inspector.evaluate((el) => el.getBoundingClientRect().bottom);
      await inspector
        .locator('.catalogue-inspector-body')
        .evaluate((el) => (el.scrollTop = el.scrollHeight));
      assert.equal(await footer.evaluate((el) => el.getBoundingClientRect().bottom), bottom);
      const pane = iframe.getByRole('separator', { name: 'Resize symbol inspector pane' });
      const startingWidth = Number(await pane.getAttribute('aria-valuenow'));
      await pane.press('ArrowLeft');
      assert.ok(Number(await pane.getAttribute('aria-valuenow')) > startingWidth);
      const nameHeader = iframe.getByRole('button', { name: 'Name', exact: true });
      await nameHeader.click({ button: 'right' });
      await iframe.getByRole('checkbox', { name: 'Description', exact: true }).click();
      const headerCell = nameHeader.locator('..');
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
      await p.keyboard.type('no such symbol name');
      assert.equal(await iframe.locator('[data-result-key]').count(), 0);
      await iframe.getByRole('searchbox', { name: 'Filter Name' }).press('Escape');
      const originalCount = await iframe.locator('[data-result-key]').count();
      await iframe.getByRole('button', { name: 'Category', exact: true }).click();
      await iframe
        .getByRole('searchbox', { name: 'Filter Category', exact: true })
        .fill('missing category');
      await iframe.getByRole('button', { name: 'Pins', exact: true }).click();
      await iframe
        .getByRole('searchbox', { name: 'Filter Pins', exact: true })
        .fill('missing pin count');
      assert.equal(await iframe.locator('[data-result-key]').count(), 0);
      assert.equal(
        await iframe
          .getByRole('group', { name: 'Column filters', exact: true })
          .getByRole('button')
          .count(),
        2,
      );
      await iframe.getByRole('button', { name: 'Clear Pins filter', exact: true }).click();
      assert.equal(await iframe.locator('[data-result-key]').count(), 0);
      await iframe.getByRole('button', { name: 'Thumbnail view', exact: true }).click();
      assert.equal(await iframe.locator('[data-result-key]').count(), 0);
      await iframe.getByRole('button', { name: 'Remove Category filter', exact: true }).click();
      assert.equal(await iframe.locator('[data-result-key]').count(), originalCount);
      await iframe.getByRole('button', { name: 'List view', exact: true }).click();
      await nameHeader.focus();
      await nameHeader.press('Enter');
      const first = iframe.locator('[data-result-key]').first();
      await first.click();
      const pinsCell = iframe
        .locator('.symbol-library-list tbody tr')
        .first()
        .getByRole('cell')
        .nth(2);
      await pinsCell.click({ position: { x: 2, y: 2 } });
      assert.equal(await pinsCell.evaluate((cell) => cell.classList.contains('selected')), true);
      assert.equal(await iframe.locator('.symbol-library-list td.selected').count(), 1);
      const item = await first.boundingBox();
      assert.ok(
        item.height > 15 && item.y >= bounds.y && item.y + item.height <= bounds.y + bounds.height,
      );
      const selectedKey = await first.getAttribute('data-result-key');
      const divider = iframe.getByRole('separator', { name: 'Resize Name column' });
      const originalWidth = Number(await divider.getAttribute('aria-valuenow'));
      await divider.press('ArrowRight');
      assert.equal(Number(await divider.getAttribute('aria-valuenow')), originalWidth + 2);
      const pins = iframe.getByRole('button', { name: 'Pins', exact: true });
      await pins.focus();
      await pins.press('Enter');
      await pins.press('Enter');
      assert.equal(await pins.locator('..').getAttribute('aria-sort'), 'descending');
      const counts = await iframe.locator('.symbol-library-list td:nth-child(3)').allTextContents();
      assert.deepEqual(
        counts.map(Number),
        counts.map(Number).sort((a, b) => b - a),
      );
      const results = iframe.locator('[data-result-key]');
      const keys = () => results.evaluateAll((buttons) => buttons.map((b) => b.dataset.resultKey));
      const orderedKeys = await keys();
      assert.equal(Number(await divider.getAttribute('aria-valuenow')), originalWidth + 2);
      await iframe.getByRole('button', { name: 'Reset column widths' }).click();
      assert.equal(Number(await divider.getAttribute('aria-valuenow')), originalWidth);
      const tree = await iframe
        .getByRole('tree', { name: 'Symbol categories and revisions' })
        .boundingBox();
      assert.ok(tree.height > 60);
      await iframe.getByRole('button', { name: 'Thumbnail view', exact: true }).click();
      assert.ok(
        await iframe
          .locator('.symbol-result-views')
          .getByRole('textbox', { name: 'Search symbol library' })
          .isVisible(),
      );
      assert.deepEqual(await keys(), orderedKeys);
      assert.equal(
        await iframe
          .locator('[data-result-key][aria-pressed="true"]')
          .getAttribute('data-result-key'),
        selectedKey,
      );
      const card = iframe.locator('[data-result-key]').last();
      await card.click({ button: 'right' });
      const menu = iframe.getByRole('dialog', { name: 'Symbol actions' });
      await menu.getByRole('button', { name: 'Duplicate', exact: true }).waitFor();
      assert.equal(await card.getAttribute('aria-pressed'), 'true');
      await p.keyboard.press('Escape');
      await iframe.locator('svg[data-thumbnail-revision]').first().waitFor();
      await until(
        async () =>
          (await iframe.locator('svg[data-thumbnail-revision]').first().boundingBox())?.height > 50,
      );
      await p
        .locator('iframe')
        .screenshot({ path: resolve(root, 'target/ui/detached-symbol-library.png') });
      await p.setViewportSize({ width: 960, height: 640 });
      assert.ok((await content.boundingBox()).height > 300);
      await iframe
        .getByRole('textbox', { name: 'Search symbol library', exact: true })
        .fill('no matching symbols xyz');
      await until(async () =>
        (await iframe.locator('.symbol-library-results').innerText()).includes('No symbols'),
      );
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
    }
  });
}
