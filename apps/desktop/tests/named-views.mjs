/** Named cameras round-trip workspace preferences without changing model/history or pending fields. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { menuCommand } from './command-surface.mjs';
import { openSymbolEditor } from './symbol-fixture.mjs';
export function registerNamedViews({ page, until, project, replaceProject, baseline }) {
  const observe = (p) =>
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
  const dialog = (p) => p.getByRole('dialog', { name: 'Named views', exact: true });
  const open = async (p) => {
    await menuCommand(p, 'View', 'workspace.camera_views');
    await dialog(p).waitFor();
    await until(
      async () =>
        !(await dialog(p).getByRole('textbox', { name: 'View name', exact: true }).isDisabled()),
    );
  };
  const close = async (p) => {
    await dialog(p).getByRole('button', { name: 'Close', exact: true }).click();
    await dialog(p).waitFor({ state: 'hidden' });
  };
  const zoom = async (p, svg) => {
    const box = await svg.boundingBox();
    await p.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
    await p.keyboard.down('Control');
    await p.mouse.wheel(0, -180);
    await p.keyboard.up('Control');
  };
  test('named sheet views save rename restore delete and reload without changing design data or selection', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    await replaceProject(structuredClone(baseline()));
    const p = await page();
    try {
      const before = await observe(p),
        svg = p.locator('svg.drawing');
      const camera = await svg.getAttribute('viewBox');
      await open(p);
      await dialog(p)
        .getByRole('textbox', { name: 'View name', exact: true })
        .fill('Harness overview');
      await dialog(p).getByRole('button', { name: 'Save current camera', exact: true }).click();
      await close(p);
      await zoom(p, svg);
      await until(async () => (await svg.getAttribute('viewBox')) !== camera);
      await open(p);
      await dialog(p)
        .getByRole('textbox', { name: 'View name', exact: true })
        .fill('Renamed overview');
      await dialog(p).getByRole('button', { name: 'Rename view', exact: true }).click();
      await dialog(p).getByRole('button', { name: 'Restore view', exact: true }).click();
      await dialog(p).waitFor({ state: 'hidden' });
      assert.equal(await svg.getAttribute('viewBox'), camera);
      await p.reload();
      await p.waitForFunction(() =>
        document.querySelector('.status-message')?.textContent?.startsWith('Ready'),
      );
      await open(p);
      assert.equal(
        await dialog(p).getByRole('combobox', { name: 'Saved views', exact: true }).inputValue(),
        'Renamed overview',
      );
      await dialog(p).getByRole('button', { name: 'Delete view', exact: true }).click();
      assert.equal(
        await dialog(p).getByRole('button', { name: 'Restore view', exact: true }).isDisabled(),
        true,
      );
      await close(p);
      const after = await observe(p);
      for (const key of ['revision', 'dirty', 'scene']) assert.deepEqual(after[key], before[key]);
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
  test('named views preserve pending fields and unsupported preferences', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    await replaceProject(structuredClone(baseline()));
    const p = await page();
    try {
      await p
        .locator('.tree-item[data-object="conductor:00000000000000000000000000000001"]')
        .click();
      const before = await observe(p);
      const number = p.getByRole('textbox', { name: 'Wire number', exact: true });
      await number.fill('PENDING');
      assert.equal(
        await p.getByRole('button', { name: 'Named views', exact: true }).isDisabled(),
        true,
      );
      assert.equal(await number.inputValue(), 'PENDING');
      assert.deepEqual((await observe(p)).revision, before.revision);
      await number.press('Escape');
      await open(p);
      await dialog(p).getByRole('textbox', { name: 'View name', exact: true }).fill('Captured');
      await close(p);
      await p.reload();
      await p.waitForFunction(() =>
        document.querySelector('.status-message')?.textContent?.startsWith('Ready'),
      );
      const raw = JSON.stringify({ version: 77, entries: [{ future: true }] });
      await p.evaluate((value) => localStorage.setItem('ecad.camera-views.v1', value), raw);
      await open(p);
      assert.equal(
        await dialog(p)
          .getByRole('button', { name: 'Save current camera', exact: true })
          .isDisabled(),
        true,
      );
      assert.equal(await p.evaluate(() => localStorage.getItem('ecad.camera-views.v1')), raw);
      await dialog(p)
        .getByRole('button', { name: 'Reset unsupported named views', exact: true })
        .click();
      await close(p);
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
  test('named views address template variants and symbol definitions through their real camera owners', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    await replaceProject(structuredClone(baseline()));
    const p = await page({ electrical: false });
    try {
      await p.getByRole('tab', { name: 'Library', exact: true }).click();
      await p.getByRole('button', { name: 'Drawing templates', exact: true }).click();
      await p.getByRole('region', { name: 'Drawing template editor', exact: true }).waitFor();
      const template = p.locator('#template-editor-panel svg.template-preview');
      await until(async () => await template.isVisible());
      const before = await observe(p),
        camera = await template.getAttribute('viewBox');
      await open(p);
      await dialog(p)
        .getByRole('textbox', { name: 'View name', exact: true })
        .fill('Template border');
      await dialog(p).getByRole('button', { name: 'Save current camera', exact: true }).click();
      await close(p);
      await zoom(p, template);
      await open(p);
      await dialog(p).getByRole('button', { name: 'Restore view', exact: true }).click();
      await dialog(p).waitFor({ state: 'hidden' });
      assert.equal(await template.getAttribute('viewBox'), camera);
      assert.deepEqual((await observe(p)).template_editor, before.template_editor);
      await p.locator('.editor-tab[data-kind="sheet"] .editor-tab-label').first().click();
      await openSymbolEditor(p);
      const svg = p.locator('#symbol-editor-panel svg.symbol-preview');
      const symbolBefore = await observe(p),
        symbolCamera = await svg.getAttribute('viewBox');
      await open(p);
      assert.equal(
        await dialog(p)
          .getByRole('combobox', { name: 'Saved views', exact: true })
          .locator('option')
          .count(),
        0,
      );
      await dialog(p).getByRole('textbox', { name: 'View name', exact: true }).fill('Symbol pins');
      await dialog(p).getByRole('button', { name: 'Save current camera', exact: true }).click();
      await close(p);
      await zoom(p, svg);
      await open(p);
      await dialog(p).getByRole('button', { name: 'Restore view', exact: true }).click();
      await dialog(p).waitFor({ state: 'hidden' });
      assert.equal(await svg.getAttribute('viewBox'), symbolCamera);
      assert.deepEqual((await observe(p)).symbol_editor, symbolBefore.symbol_editor);
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
}
