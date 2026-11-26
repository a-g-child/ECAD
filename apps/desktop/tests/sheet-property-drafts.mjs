import { activeSheetId, openProjectSheet } from './sheet-navigation.mjs';
/** Whole inspector proposals retain original targets and guard navigation/lifecycle. */
import { test } from 'node:test';
import assert from 'node:assert/strict';

export function registerSheetPropertyDrafts({
  page,
  until,
  replaceProject,
  baseline,
  pressAction,
}) {
  const label = 'label:00000000000000000000000000000001';
  const route = 'route:00000000000000000000000000000001';
  const ready = (p) =>
    until(
      async () => !(await p.locator('.quick-access [data-action="document.save"]').isDisabled()),
    );
  const input = (p, key) =>
    p.locator(`[data-property="${key}"] :is(textarea,input:not([type="color"]))`);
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
  test('double-click a placed annotation to edit on the sheet, cancel and undo', async () => {
    const p = await page();
    const ink = p.locator(`svg.drawing [data-object="${label}"] text.ink`);
    const field = p.getByRole('textbox', { name: 'Placed text', exact: true });
    const original = await ink.getAttribute('aria-label');
    await ink.dblclick();
    await field.fill('Temporary');
    await field.press('Escape');
    await field.waitFor({ state: 'detached' });
    assert.equal(await ink.getAttribute('aria-label'), original);
    await ink.dblclick();
    await field.fill('First line');
    await field.press('End');
    await field.press('Enter');
    await field.pressSequentially('Second line');
    await field.press('Control+Enter');
    await field.waitFor({ state: 'detached' });
    await until(async () => (await ink.getAttribute('aria-label')) === 'First line\nSecond line');
    await pressAction(p, 'Undo', 'Undo complete');
    assert.equal(await ink.getAttribute('aria-label'), original);
    await ink.dblclick();
    await field.fill('Click away');
    await p.mouse.click(5, 5);
    await field.waitFor({ state: 'detached' });
    assert.equal(await ink.getAttribute('aria-label'), 'Click away');
    assert.deepEqual(p.errors, []);
    await p.close();
  });
  async function fixture() {
    const data = structuredClone(baseline());
    const second = {
      ...data.sheets[0],
      id: 'd'.repeat(32),
      number: '002',
      title: 'Inspector destination',
      placement: null,
    };
    data.sheets.push(second);
    data.drawing_documents[0].sheets.push(second.id);
    await replaceProject(data);
    return { first: data.sheets[0].id, second: second.id };
  }
  test('pending inspector input blocks explorer sheet dragging without committing or losing the proposal', async () => {
    const ids = await fixture();
    const p = await page({ electrical: false });
    await p.locator(`svg.drawing [data-object="${label}"]`).first().click();
    await input(p, 'drawing_text').waitFor();
    const before = await snapshot(p);
    await input(p, 'drawing_text').evaluate((field) => {
      field.value = 'Keep this pending drag proposal';
      field.dispatchEvent(new Event('input', { bubbles: true }));
    });
    await until(async () => !!(await snapshot(p)).inspector_pending);
    const source = p.locator(`.tree button[data-sheet="${ids.first}"]`);
    const target = p.locator(`.tree button[data-sheet="${ids.second}"]`);
    assert.equal(await source.getAttribute('draggable'), 'false');
    const transfer = await p.evaluateHandle(() => new DataTransfer());
    await source.dispatchEvent('dragstart', { dataTransfer: transfer });
    const box = await target.boundingBox();
    await target.dispatchEvent('dragover', { dataTransfer: transfer, clientY: box.y + 24 });
    await target.dispatchEvent('drop', { dataTransfer: transfer, clientY: box.y + 24 });
    const after = await snapshot(p);
    assert.deepEqual(after.revision, before.revision);
    assert.deepEqual(after.drawing_documents, before.drawing_documents);
    assert.ok(after.inspector_pending);
    assert.equal(await input(p, 'drawing_text').inputValue(), 'Keep this pending drag proposal');
    assert.equal(await p.locator('[data-sheet-drop],.sheet-dragging').count(), 0);
    await input(p, 'drawing_text').press('Escape');
    await until(async () => !(await snapshot(p)).inspector_pending);
    await transfer.dispose();
    assert.deepEqual(p.errors, []);
    await p.close();
  });
  test('pending sheet fields reject navigation atomically, then commit once to the original selection before tab activation', async () => {
    const ids = await fixture();
    const p = await page();
    await openProjectSheet(p, ids.second);
    await openProjectSheet(p, ids.first);
    await ready(p);
    await p.locator(`.tree-item[data-object="${label}"]`).click();
    const original = await input(p, 'drawing_text').inputValue();
    const originalScene = (await snapshot(p)).scene;
    // Stage several fields in one input transaction without introducing a focus/blur boundary.
    await p.locator('.sheet-inspector').evaluate((root) => {
      for (const [key, value] of [
        ['drawing_text', 'One captured proposal'],
        ['text_height', '0'],
      ]) {
        const field = root.querySelector(`[data-property="${key}"] :is(textarea,input)`);
        field.value = value;
        field.dispatchEvent(new Event('input', { bubbles: true }));
      }
    });
    await until(async () => !!(await snapshot(p)).inspector_pending);
    await p.locator(`.tree-item[data-object="${route}"]`).click();
    await until(async () =>
      (await p.locator('.status-message').getAttribute('class')).includes('error'),
    );
    assert.equal(await input(p, 'drawing_text').inputValue(), 'One captured proposal');
    assert.equal(await input(p, 'text_height').inputValue(), '0');
    assert.deepEqual((await snapshot(p)).scene, originalScene);
    await openProjectSheet(p, ids.second);
    await until(async () => (await activeSheetId(p)) === ids.first);
    // Repairing the proposal permits tab navigation; both fields are one history edit.
    await input(p, 'text_height').fill('4200');
    await openProjectSheet(p, ids.second);
    await until(async () => (await activeSheetId(p)) === ids.second);
    await ready(p);
    const committed = await snapshot(p);
    assert.equal(committed.inspector_pending, null);
    const text = committed.scene.find(
      (row) => row.target.kind === 'label' && row.target.id.endsWith('1'),
    );
    assert.equal(text.label, 'One captured proposal');
    assert.equal(text.text_height, 4.2);
    await pressAction(p, 'Undo', 'Undo complete');
    assert.deepEqual((await snapshot(p)).scene, originalScene);
    await openProjectSheet(p, ids.first);
    await ready(p);
    await p.locator(`.tree-item[data-object="${label}"]`).click();
    await until(async () => (await input(p, 'drawing_text').inputValue()) === original);
    assert.deepEqual(p.errors, []);
    await p.close();
  });
  test('delayed sheet completion keeps its original target and the last canvas selection wins without starting a drag', async () => {
    await fixture();
    const p = await page();
    await p.locator(`.tree-item[data-object="${label}"]`).click();
    const before = (await snapshot(p)).scene;
    const anchors = p.locator('svg.drawing [data-object^="anchor:"] circle.ink');
    const point = (node) =>
      node.evaluate((n) => {
        const box = n.getBoundingClientRect();
        return { x: box.x + box.width / 2, y: box.y + box.height / 2 };
      });
    const a = await point(anchors.first());
    const b = await point(anchors.last());
    const target = await anchors.last().evaluate((n) => n.closest('[data-object]').dataset.object);
    let commits = 0;
    await p.route('**/bridge', async (intercept) => {
      if (intercept.request().postDataJSON().type === 'edit_properties') {
        commits++;
        await new Promise((resolve) => setTimeout(resolve, 350));
      }
      await intercept.continue();
    });
    await input(p, 'drawing_text').fill('Original annotation only');
    await p.mouse.click(a.x, a.y);
    await p.mouse.click(b.x, b.y);
    await until(
      async () => (await p.locator(`svg.drawing [data-object="${target}"].selected`).count()) === 1,
    );
    await ready(p);
    assert.equal(commits, 1);
    const after = (await snapshot(p)).scene;
    assert.deepEqual(
      after.filter((row) => row.target.kind !== 'label'),
      before.filter((row) => row.target.kind !== 'label'),
    );
    assert.equal(
      after.find((row) => row.target.kind === 'label').label,
      'Original annotation only',
    );
    await p.unroute('**/bridge');
    await pressAction(p, 'Undo', 'Undo complete');
    assert.deepEqual((await snapshot(p)).scene, before);
    assert.deepEqual(p.errors, []);
    await p.close();
  });
  test('an interrupted inspector retains its native lifecycle guard and exposes explicit recovery after frontend reload', async () => {
    await fixture();
    const p = await page();
    await p.locator(`.tree-item[data-object="${label}"]`).click();
    const original = (await snapshot(p)).scene;
    await input(p, 'text_height').fill('0');
    await until(async () => !!(await snapshot(p)).inspector_pending);
    await p.reload();
    const revert = p.getByRole('button', { name: 'Revert pending sheet fields', exact: true });
    await revert.waitFor();
    assert.equal((await snapshot(p)).dirty, true);
    assert.deepEqual((await snapshot(p)).scene, original);
    await revert.click();
    await until(async () => (await snapshot(p)).inspector_pending === null);
    await input(p, 'text_height').waitFor();
    assert.notEqual(await input(p, 'text_height').inputValue(), '0');
    assert.equal((await snapshot(p)).dirty, false);
    assert.deepEqual(p.errors, []);
    await p.close();
  });
  test('Save explicitly completes a focused sheet field before writing the checkpoint and preserves one-step history', async () => {
    await fixture();
    const p = await page();
    await p.locator(`.tree-item[data-object="${label}"]`).click();
    const before = (await snapshot(p)).scene;
    await input(p, 'drawing_text').fill('Saved from focused properties');
    await p.locator('.quick-access [data-action="document.save"]').click();
    await until(async () => {
      const state = await snapshot(p);
      return (
        !state.dirty &&
        !state.inspector_pending &&
        state.scene.some((row) => row.label === 'Saved from focused properties')
      );
    });
    await ready(p);
    await pressAction(p, 'Undo', 'Undo complete');
    assert.deepEqual((await snapshot(p)).scene, before);
    assert.equal((await snapshot(p)).dirty, true);
    await pressAction(p, 'Redo', 'Redo complete');
    assert.equal((await snapshot(p)).dirty, false);
    assert.deepEqual(p.errors, []);
    await p.close();
  });
  test('explicit revert recovers a lost successful commit reply without replaying or undoing the document', async () => {
    await fixture();
    const p = await page();
    await p.locator(`.tree-item[data-object="${label}"]`).click();
    const before = (await snapshot(p)).scene;
    let commits = 0;
    await p.route('**/bridge', async (intercept) => {
      if (intercept.request().postDataJSON().type === 'edit_properties') {
        commits++;
        await intercept.fetch();
        await intercept.fulfill({
          status: 503,
          contentType: 'application/json',
          body: JSON.stringify({
            error: { code: 'transport', message: 'Commit reply was interrupted' },
          }),
        });
      } else await intercept.continue();
    });
    await input(p, 'drawing_text').fill('Committed before the reply was lost');
    await input(p, 'drawing_text').press('Control+Enter');
    await until(async () =>
      (await p.locator('.status-message').textContent()).includes('reply was interrupted'),
    );
    assert.equal((await snapshot(p)).inspector_pending, null);
    assert.equal(
      await input(p, 'drawing_text').inputValue(),
      'Committed before the reply was lost',
    );
    await input(p, 'drawing_text').press('Escape');
    await until(
      async () =>
        (await p.locator('.status-message').textContent()) ===
        'Sheet fields reset to current document',
    );
    assert.equal(commits, 1);
    await p.unroute('**/bridge');
    await p.locator(`.tree-item[data-object="${route}"]`).click();
    await input(p, 'stroke_width').waitFor();
    assert.equal(
      (await snapshot(p)).scene.find((row) => row.target.kind === 'label').label,
      'Committed before the reply was lost',
    );
    await pressAction(p, 'Undo', 'Undo complete');
    assert.deepEqual((await snapshot(p)).scene, before);
    assert.deepEqual(p.errors, []);
    await p.close();
  });
}
