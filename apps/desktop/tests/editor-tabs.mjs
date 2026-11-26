import { activeSheetId, openProjectSheet } from './sheet-navigation.mjs';
import { clickCommand, commandControl } from './command-surface.mjs';
/** Shared editor tabs exercise real sessions, histories and contextual input guards. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { resolve } from 'node:path';
export function registerEditorTabTests({
  page,
  button,
  until,
  replaceProject,
  baseline,
  root,
  pressAction,
}) {
  const tabs = (p) => p.getByRole('tablist', { name: 'Open visual editors' });
  const editor = (p) => p.getByRole('region', { name: 'Drawing template editor', exact: true });
  const selected = (p) => tabs(p).locator('[aria-selected="true"]');
  const camera = (p) => p.locator('svg.drawing').getAttribute('viewBox');
  async function ready(p) {
    await until(
      async () =>
        !(await p.locator('.quick-access button[data-action="document.save"]').isDisabled()),
    );
  }
  async function switchSheet(p, id) {
    await openProjectSheet(p, id);
    await until(async () => (await activeSheetId(p)) === id);
    await ready(p);
  }
  async function menu(p, id) {
    await p
      .locator('.menu')
      .filter({ has: p.locator('summary', { hasText: /^View$/ }) })
      .locator('summary')
      .click();
    await p.locator(`.menu-popup [data-action="${id}"]`).click();
    await ready(p);
  }
  async function fixture() {
    const data = structuredClone(baseline());
    const second = {
      ...data.sheets[0],
      id: '2'.repeat(32),
      number: '002',
      title: 'Service sheet',
      placement: null,
    };
    data.sheets.push(second);
    data.drawing_documents[0].sheets.push(second.id);
    await replaceProject(data);
    return { first: data.sheets[0].id, second: second.id };
  }
  test('sheet tabs retain camera/selection, reorder accessibly, close views and keep an intentional empty workspace', async () => {
    const { first, second } = await fixture();
    const p = await page();
    const strip = await p.locator('.drawing-tabs').boundingBox();
    const center = await p.locator('.editor-center').boundingBox();
    const status = await p.locator('.statusbar').boundingBox();
    assert.ok(strip.y > center.y);
    assert.ok(strip.y + strip.height <= center.y + center.height);
    assert.ok(strip.y + strip.height <= status.y);
    assert.ok(
      parseFloat(
        await tabs(p)
          .locator('.editor-tab')
          .first()
          .evaluate((n) => getComputedStyle(n).borderRadius),
      ) >= 14,
    );
    assert.equal(await tabs(p).locator('.editor-tab').first().getAttribute('data-kind'), 'sheet');
    assert.equal(await tabs(p).getByRole('tab').count(), 1);
    const firstLabel = await selected(p).getAttribute('aria-label');
    const anchor = 'anchor:00000000000000000000000000000001';
    await p.locator(`.tree-item[data-object="${anchor}"]`).click();
    const box = await p.locator('.canvas').boundingBox();
    await p.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
    const initialCamera = await camera(p);
    await p.mouse.wheel(0, -160);
    await until(async () => (await camera(p)) !== initialCamera);
    const retained = await camera(p);
    await switchSheet(p, second);
    assert.equal(await tabs(p).getByRole('tab').count(), 2);
    await tabs(p).getByRole('tab', { name: firstLabel, exact: true }).click();
    await until(async () => (await activeSheetId(p)) === first);
    await ready(p);
    assert.equal(await selected(p).evaluate((node) => node === document.activeElement), true);
    assert.equal(await camera(p), retained);
    assert.equal(await p.locator(`svg.drawing [data-object="${anchor}"].selected`).count(), 1);
    await selected(p).focus();
    await p.keyboard.press('ArrowRight');
    assert.equal(await activeSheetId(p), first);
    await p.keyboard.press('Enter');
    await until(async () => (await activeSheetId(p)) === second);
    await ready(p);
    await menu(p, 'workspace.editor.activate');
    assert.equal(
      await p
        .getByRole('combobox', { name: 'Open editors', exact: true })
        .evaluate((node) => node === document.activeElement),
      true,
    );
    await menu(p, 'workspace.editor.move_left');
    assert.match(await tabs(p).getByRole('tab').first().textContent(), /002/);
    await menu(p, 'workspace.editor.next');
    await until(async () => (await activeSheetId(p)) === first);
    await tabs(p).locator('.editor-tab').nth(1).dragTo(tabs(p).locator('.editor-tab').first());
    await until(
      async () =>
        (await tabs(p).getByRole('tab').first().getAttribute('aria-label')) === firstLabel,
    );
    await ready(p);
    await p.locator('.canvas').focus();
    await p.keyboard.press('t');
    const text = p.getByRole('textbox', { name: 'Annotation text', exact: true });
    await text.waitFor();
    assert.equal(await tabs(p).getByRole('tab').first().isDisabled(), true);
    await tabs(p).getByRole('tab').first().click({ force: true });
    assert.equal(await activeSheetId(p), first);
    await text.press('Escape');
    await ready(p);
    await p.getByRole('button', { name: 'Close 002 · Service sheet', exact: true }).click();
    await until(async () => (await tabs(p).getByRole('tab').count()) === 1);
    assert.equal(await camera(p), retained);
    await p.getByRole('button', { name: `Close ${firstLabel}`, exact: true }).click();
    await until(async () => (await tabs(p).getByRole('tab').count()) === 0);
    assert.match(await p.locator('.canvas-empty').textContent(), /No open drawing sheets/);
    await pressAction(p, 'Save project', 'Project saved');
    assert.equal(await tabs(p).getByRole('tab').count(), 0);
    await switchSheet(p, first);
    assert.equal(await tabs(p).getByRole('tab').count(), 1);
    assert.deepEqual(p.errors, []);
    await p.close();
  });
  test('removing the active sheet does not reopen a deliberately closed view and undo keeps the empty workspace', async () => {
    const { first, second } = await fixture();
    const p = await page();
    const firstLabel = await selected(p).getAttribute('aria-label');
    await switchSheet(p, second);
    await p.getByRole('button', { name: `Close ${firstLabel}`, exact: true }).click();
    await until(async () => (await tabs(p).getByRole('tab').count()) === 1);
    await ready(p);
    await clickCommand(p, 'Sheets and paper');
    const dialog = p.getByRole('dialog', { name: 'Sheets and paper', exact: true });
    await dialog.waitFor();
    await dialog.getByRole('button', { name: 'Remove sheet', exact: true }).click();
    await dialog.waitFor({ state: 'hidden' });
    await until(async () => (await tabs(p).getByRole('tab').count()) === 0);
    assert.match(await p.locator('.canvas-empty').textContent(), /No open drawing sheets/);
    await pressAction(p, 'Undo', 'Undo complete');
    assert.equal(await tabs(p).getByRole('tab').count(), 0);
    await switchSheet(p, first);
    assert.equal(await tabs(p).getByRole('tab').count(), 1);
    assert.deepEqual(p.errors, []);
    await p.close();
  });
  test('template and sheet tabs share one strip, retain independent state and guard invalid fields and dirty close', async () => {
    await fixture();
    const p = await page();
    const sheetKey = await selected(p).getAttribute('data-editor-key');
    const explorerPane = await p.locator('.project-pane').elementHandle();
    const inspectorPane = await p.locator('.inspector-pane').elementHandle();
    const zoomStatus = p.locator('[aria-label="Editor zoom"]');
    const selectionStatus = p.locator('[aria-label="Editor selection"]');
    const expectedZoom = (svg) =>
      svg.evaluate((node) => {
        const matrix = node.getScreenCTM();
        return `${Math.round((Math.hypot(matrix.a, matrix.b) * 25.4 * 100) / 96)}%`;
      });
    await p.locator('.tree-item[data-object="anchor:00000000000000000000000000000001"]').click();
    await until(async () => (await selectionStatus.textContent()) === '1 selected');
    assert.equal(await zoomStatus.textContent(), await expectedZoom(p.locator('svg.drawing')));
    const sheetCamera = await camera(p);
    await p.getByRole('tab', { name: 'Library', exact: true }).click();
    await button(p, 'Drawing templates').click();
    await editor(p).waitFor();
    assert.equal(await p.locator('.project-pane').count(), 1);
    assert.equal(await p.locator('.inspector-pane').count(), 1);
    assert.equal(
      await explorerPane.evaluate((node) => node === document.querySelector('.project-pane')),
      true,
    );
    assert.equal(
      await inspectorPane.evaluate((node) => node === document.querySelector('.inspector-pane')),
      true,
    );
    assert.equal(
      await p.getByRole('button', { name: 'Collapse properties pane', exact: true }).count(),
      1,
    );
    await until(async () => (await selectionStatus.textContent()) === 'No selection');
    const ribbon = p.getByRole('tabpanel', { name: 'Template', exact: true });
    await until(
      async () =>
        !(await ribbon
          .getByRole('button', { name: 'Draw template text', exact: true })
          .isDisabled()),
    );
    await clickCommand(p, 'New template', ribbon);
    const name = editor(p).getByRole('textbox', { name: 'Template name', exact: true });
    await until(async () => (await name.inputValue()) === 'New drawing template');
    const preview = editor(p).locator('.template-preview');
    const bounds = await preview.boundingBox();
    await p.mouse.move(bounds.x + bounds.width / 2, bounds.y + bounds.height / 2);
    const before = await preview.getAttribute('viewBox');
    await p.mouse.wheel(0, -120);
    await until(async () => (await preview.getAttribute('viewBox')) !== before);
    const retained = await preview.getAttribute('viewBox');
    await until(async () => (await zoomStatus.textContent()) === (await expectedZoom(preview)));
    // A background sheet resize/render must not replace the active template's footer.
    await p.setViewportSize({ width: 1280, height: 800 });
    await until(async () => (await zoomStatus.textContent()) === (await expectedZoom(preview)));
    await p.setViewportSize({ width: 1360, height: 880 });
    await name.fill('Retained company template');
    await tabs(p).locator(`[role="tab"][data-editor-key="${sheetKey}"]`).click();
    await editor(p).waitFor({ state: 'hidden' });
    await ready(p);
    assert.equal(await camera(p), sheetCamera);
    await until(async () => (await selectionStatus.textContent()) === '1 selected');
    await until(
      async () =>
        (await zoomStatus.textContent()) === (await expectedZoom(p.locator('svg.drawing'))),
    );
    const templateTab = tabs(p).getByRole('tab', { name: /Template: Retained company template/ });
    assert.equal(await templateTab.count(), 1);
    await templateTab.click();
    await editor(p).waitFor();
    assert.equal(await name.inputValue(), 'Retained company template');
    assert.equal(await preview.getAttribute('viewBox'), retained);
    await until(async () => (await selectionStatus.textContent()) === 'No selection');
    // Template selection uses the same footer, with editor-specific terminology.
    await editor(p)
      .getByRole('button', { name: 'Table 1 · select all cells', exact: true })
      .click();
    await until(async () => /cells selected/.test(await selectionStatus.textContent()));
    await editor(p).getByRole('button', { name: 'Template properties', exact: true }).click();
    await until(async () => (await selectionStatus.textContent()) === 'No selection');
    assert.equal(await tabs(p).getByRole('tab').count(), 2);
    await name.fill('');
    await tabs(p).locator(`[role="tab"][data-editor-key="${sheetKey}"]`).click();
    await until(async () =>
      (await p.locator('.status-message').getAttribute('class')).includes('error'),
    );
    assert.equal(await editor(p).isVisible(), true);
    assert.equal(await name.inputValue(), '');
    await name.press('Escape');
    await until(async () => (await name.inputValue()) === 'Retained company template');
    await p.setViewportSize({ width: 960, height: 640 });
    assert.equal(
      await p.locator('.workspace').evaluate((node) => node.scrollWidth > node.clientWidth),
      false,
    );
    await p.screenshot({ path: resolve(root, 'target/ui/editor-tabs.png') });
    const close = p.getByRole('button', {
      name: 'Close Template: Retained company template',
      exact: true,
    });
    await close.click();
    const dialog = p.getByRole('dialog', { name: 'Close template draft' });
    await dialog.waitFor();
    await dialog.getByRole('button', { name: 'Cancel', exact: true }).click();
    assert.equal(await templateTab.count(), 1);
    await ready(p);
    await close.click();
    await dialog.waitFor();
    await dialog.getByRole('button', { name: 'Discard draft', exact: true }).click();
    await editor(p).waitFor({ state: 'hidden' });
    assert.equal(await templateTab.count(), 0);
    assert.equal(await tabs(p).getByRole('tab').count(), 1);
    assert.deepEqual(p.errors, []);
    await p.close();
  });
}
