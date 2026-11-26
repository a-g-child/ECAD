/** Menu navigation stays local; presentation never commits an editor draft. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { resolve } from 'node:path';
import { menuCommand } from './command-surface.mjs';

export function registerHeaderMenus({ page, until, root }) {
  const menu = (p, name) =>
    p
      .locator('.menubar .menu')
      .filter({ has: p.locator('summary', { hasText: new RegExp(`^${name}$`) }) });
  const observed = (p) =>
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
  const ready = (p) =>
    until(
      async () => !(await p.locator('.quick-access [data-action="document.save"]').isDisabled()),
    );

  test('workspace menus bound long lists and share icons shortcuts and local keyboard navigation', async () => {
    const p = await page();
    try {
      await p.setViewportSize({ width: 960, height: 640 });
      const before = await observed(p);
      const center = await p.locator('.editor-center').boundingBox();
      const edit = menu(p, 'Edit');
      await edit.locator('summary').focus();
      await p.keyboard.press('ArrowDown');
      const first = edit.locator('button:not(:disabled)').first();
      assert.equal(await first.evaluate((n) => n === document.activeElement), true);
      await p.keyboard.press('End');
      const last = edit.locator('button:not(:disabled)').last();
      assert.equal(await last.evaluate((n) => n === document.activeElement), true);
      const popup = edit.locator('.menu-popup');
      assert.ok((await popup.evaluate((n) => n.scrollTop)) > 0);
      const box = await popup.boundingBox();
      assert.ok(box.y >= 0 && box.y + box.height <= 640);
      const row = await last.boundingBox();
      assert.ok(row.y >= box.y && row.y + row.height <= box.y + box.height);
      await p.keyboard.press('ArrowDown');
      assert.equal(await first.evaluate((n) => n === document.activeElement), true);
      await p.keyboard.press('ArrowRight');
      const view = menu(p, 'View');
      assert.equal(await view.evaluate((n) => n.open), true);
      assert.equal(await p.locator('.menubar .menu[open]').count(), 1);
      await p.keyboard.press('Escape');
      assert.equal(
        await view.locator('summary').evaluate((n) => n === document.activeElement),
        true,
      );
      assert.equal(await p.locator('.menubar .menu[open]').count(), 0);
      const file = menu(p, 'File');
      await file.locator('summary').click();
      const save = file.locator('[data-action="document.save"]');
      assert.equal(await save.locator('svg').getAttribute('data-icon'), 'save');
      assert.equal(
        await save.locator('[data-action-shortcut]').textContent(),
        before.actions.find((a) => a.id === 'document.save').shortcuts.join(' / '),
      );
      assert.equal(await save.getAttribute('aria-label'), 'Save');
      await save.focus();
      await p.keyboard.press('Enter');
      await p.waitForFunction(
        () => document.querySelector('.status-message')?.textContent === 'Project saved',
      );
      await ready(p);
      assert.equal(await file.evaluate((n) => n.open), false);
      assert.deepEqual((await observed(p)).revision, before.revision);
      assert.deepEqual(await p.locator('.editor-center').boundingBox(), center);
      await edit.locator('summary').click();
      const move = edit.locator('[data-action="drawing.selection.move"]');
      assert.equal(await move.isDisabled(), true);
      assert.match(await move.getAttribute('title'), /[Ss]elect/);
      await p.screenshot({ path: resolve(root, 'target/ui/menu-compact.png') });
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
    }
  });

  test('menu Escape outside dismissal and composition preserve pending inspector text and history', async () => {
    const p = await page();
    try {
      await p.locator('.tree-item[data-object="label:00000000000000000000000000000001"]').click();
      const font = p.locator('[data-property="font_family"] textarea');
      await font.waitFor();
      await font.fill('Pending header menu font');
      await until(async () => !!(await observed(p)).inspector_pending);
      const before = await observed(p);
      const view = menu(p, 'View');
      const summary = view.locator('summary');
      await summary.focus();
      await summary.dispatchEvent('compositionstart');
      await summary.dispatchEvent('keydown', { key: 'ArrowDown', isComposing: true });
      assert.equal(await view.evaluate((n) => n.open), false);
      await summary.dispatchEvent('compositionend');
      await p.keyboard.press('ArrowDown');
      await p.keyboard.press('Escape');
      assert.equal(await font.inputValue(), 'Pending header menu font');
      assert.deepEqual((await observed(p)).revision, before.revision);
      await summary.click();
      const enabled = view.locator('button:not(:disabled)').first();
      assert.equal(
        await enabled.evaluate((n) =>
          n.dispatchEvent(
            new KeyboardEvent('keydown', {
              key: 'Enter',
              repeat: true,
              bubbles: true,
              cancelable: true,
            }),
          ),
        ),
        false,
      );
      await p.getByRole('tab', { name: 'Review', exact: true }).click();
      assert.equal(await p.locator('.menubar .menu[open]').count(), 0);
      assert.equal(await font.inputValue(), 'Pending header menu font');
      assert.deepEqual((await observed(p)).revision, before.revision);
      await font.press('Escape');
      await until(
        async () =>
          !(await observed(p)).inspector_pending &&
          (await font.inputValue()) !== 'Pending header menu font',
      );
      await ready(p);
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
    }
  });

  test('shared headers and dark comfortable menus retain pane bounds and accessible toggle controls', async () => {
    const p = await page();
    try {
      await p.setViewportSize({ width: 960, height: 640 });
      const center = await p.locator('.editor-center').boundingBox();
      await menuCommand(p, 'View', 'workspace.appearance');
      const d = p.getByRole('dialog', { name: 'Preferences', exact: true });
      await d.getByRole('radio', { name: 'Dark', exact: true }).check();
      await d.getByRole('radio', { name: 'Comfortable', exact: true }).check();
      await d.getByRole('button', { name: 'OK', exact: true }).click();
      await d.waitFor({ state: 'hidden' });
      for (const header of await p.locator('.editor-surface > .pane > .pane-header').all()) {
        assert.equal((await header.boundingBox()).height, 32);
        const title = header.locator(':scope > strong');
        assert.equal(await title.evaluate((n) => n.scrollWidth > n.clientWidth), false);
        assert.equal(await title.evaluate((n) => getComputedStyle(n).fontSize), '13px');
        assert.equal(await header.locator('.pane-toggle svg').count(), 1);
      }
      const toggle = p.getByRole('button', { name: 'Collapse explorer pane', exact: true });
      assert.equal(await toggle.locator('svg').getAttribute('data-icon'), 'chevronLeft');
      await toggle.click();
      await ready(p);
      await p.getByRole('button', { name: 'Expand explorer pane', exact: true }).click();
      await ready(p);
      assert.deepEqual(await p.locator('.editor-center').boundingBox(), center);
      const view = menu(p, 'View');
      await view.locator('summary').focus();
      await p.keyboard.press('ArrowDown');
      assert.equal(
        await view
          .locator('.menu-entry')
          .first()
          .evaluate((n) => getComputedStyle(n).minHeight),
        '36px',
      );
      const inspecting = view.locator('[data-action="workspace.layout.inspecting"]');
      assert.equal(await inspecting.getAttribute('aria-pressed'), 'true');
      assert.equal(
        await inspecting.locator('.menu-check').evaluate((n) => getComputedStyle(n).visibility),
        'visible',
      );
      const box = await view.locator('.menu-popup').boundingBox();
      assert.ok(box.y + box.height <= 640);
      await p.screenshot({ path: resolve(root, 'target/ui/menu-comfortable-dark.png') });
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
    }
  });
}
