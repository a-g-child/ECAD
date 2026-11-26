/** Real workbench glyphs and density retain navigation, selection and canvas bounds. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { resolve } from 'node:path';
import { menuCommand } from './command-surface.mjs';

export function registerWorkbenchPresentation({ page, until, root }) {
  test('overlay workbench surfaces leave gutters available to drawing input and retain bounded menus and keyboard rails', async () => {
    const p = await page();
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
    const ready = () =>
      until(
        async () => !(await p.locator('.quick-access [data-action="document.save"]').isDisabled()),
      );
    try {
      await p.getByRole('tab', { name: 'Drawing', exact: true }).click();
      await p.locator('.tree-item[data-object="label:00000000000000000000000000000001"]').click();
      const before = await snapshot();
      const selection = await p.locator('.canvas svg [data-object].selected').count();
      for (const [theme, density] of [
        ['Light', 'Compact'],
        ['Dark', 'Comfortable'],
      ]) {
        await menuCommand(p, 'View', 'workspace.appearance');
        const prefs = p.getByRole('dialog', { name: 'Preferences', exact: true });
        await prefs.getByRole('radio', { name: theme, exact: true }).check();
        await prefs.getByRole('radio', { name: density, exact: true }).check();
        await prefs.getByRole('button', { name: 'OK', exact: true }).click();
        for (const width of [1360, 960]) {
          await p.setViewportSize({ width, height: width === 960 ? 640 : 880 });
          const ribbon = await p.locator('.ribbon').boundingBox();
          const left = await p.locator('.project-pane').boundingBox();
          const right = await p.locator('.inspector-pane').boundingBox();
          const center = await p.locator('.editor-center').boundingBox();
          assert.equal(ribbon.height, 96);
          assert.equal(ribbon.x, 8);
          assert.equal(ribbon.x + ribbon.width, width - 8);
          assert.equal(left.y - ribbon.y - ribbon.height, 8);
          assert.equal(center.x, 0);
          assert.equal(center.width, width);
          assert.ok(left.x + left.width < right.x);
          assert.equal(right.x + right.width, width - 8);
          for (const node of await p.locator('.ribbon, .editor-surface > .pane').all()) {
            assert.ok(
              parseFloat(await node.evaluate((n) => getComputedStyle(n).borderTopLeftRadius)) > 0,
            );
            assert.equal(await node.evaluate((n) => getComputedStyle(n).boxShadow), 'none');
          }
          const gap = { x: left.x + left.width + 4, y: left.y + 50 };
          assert.equal(
            await p.evaluate(
              ({ x, y }) => !!document.elementFromPoint(x, y)?.closest('.editor-canvas'),
              gap,
            ),
            true,
          );
          assert.equal(await p.locator('.canvas svg [data-object].selected').count(), selection);
          const field = p.locator('[data-property="drawing_text"] textarea');
          await field.focus();
          assert.equal(await field.evaluate((n) => n === document.activeElement), true);
          const tabsBefore = await p.locator('.drawing-tabs').boundingBox();
          await p.getByRole('button', { name: 'Collapse properties pane', exact: true }).focus();
          await p.keyboard.press('Enter');
          await ready();
          assert.deepEqual(await p.locator('.editor-center').boundingBox(), center);
          assert.ok((await p.locator('.drawing-tabs').boundingBox()).width > tabsBefore.width);
          const rail = p.getByRole('button', { name: 'Expand properties pane', exact: true });
          await rail.focus();
          await p.keyboard.press('Enter');
          await ready();
          assert.deepEqual(await p.locator('.editor-center').boundingBox(), center);
          await p.locator('.ribbon-panel:not([hidden]) .ribbon-management').click();
          const menu = p.locator('dialog.command-menu[open]');
          await menu.waitFor();
          const bounds = await menu.boundingBox();
          assert.ok(
            bounds.x >= 0 &&
              bounds.x + bounds.width <= width &&
              bounds.y + bounds.height <= p.viewportSize().height,
          );
          await p.keyboard.press('Escape');
          await menu.waitFor({ state: 'hidden' });
          await p.screenshot({
            path: resolve(root, `target/ui/floating-workbench-${theme.toLowerCase()}-${width}.png`),
          });
        }
      }
      const after = await snapshot();
      for (const key of ['revision', 'dirty', 'scene']) assert.deepEqual(after[key], before[key]);
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
    }
  });
  test('workbench glyphs align hierarchy rows and retain narrow ribbon captions across appearances', async () => {
    const p = await page();
    await p.setViewportSize({ width: 960, height: 640 });
    const center = await p.locator('.editor-center').boundingBox();
    const drawing = p.getByRole('tabpanel', { name: 'Drawing', exact: true });
    for (const [action, glyph] of [
      ['drawing.line.create', 'line'],
      ['drawing.polyline.create', 'path'],
      ['drawing.rectangle.create', 'rectangle'],
      ['drawing.picture', 'picture'],
    ]) {
      assert.equal(
        await drawing.locator(`[data-action="${action}"] svg`).getAttribute('data-icon'),
        glyph,
      );
    }
    for (const [theme, density, height] of [
      ['light', 'compact', 28],
      ['dark', 'comfortable', 32],
    ]) {
      await p.evaluate(
        ({ theme, density }) => {
          localStorage.setItem(
            'ecad.appearance.v1',
            JSON.stringify({ version: 1, theme, density }),
          );
        },
        { theme, density },
      );
      await p.reload();
      await p.waitForFunction(() =>
        document.querySelector('.status-message')?.textContent?.startsWith('Ready'),
      );
      assert.equal(await p.locator('html').getAttribute('data-theme'), theme);
      assert.deepEqual(await p.locator('.editor-center').boundingBox(), center);
      assert.equal((await p.locator('.ribbon').boundingBox()).height, 96);
      assert.equal(await drawing.evaluate((n) => n.scrollWidth > n.clientWidth), false);
      assert.deepEqual(
        await drawing
          .locator('.ribbon-commands .ribbon-caption')
          .evaluateAll((nodes) =>
            nodes.filter((n) => n.scrollWidth > n.clientWidth).map((n) => n.textContent),
          ),
        [],
      );
      assert.equal(
        (await drawing.locator('[data-action="drawing.line.create"] svg').boundingBox()).width,
        24,
      );
      await p.getByRole('button', { name: 'Electrical explorer', exact: true }).click();
      await until(
        async () => !(await p.locator('.quick-access [data-action="document.save"]').isDisabled()),
      );
      const tree = p.locator('.tree[data-mode="electrical"]');
      const device = tree.locator('button[data-object^="device:"]').first();
      const terminal = device
        .locator('xpath=ancestor::details[1]')
        .locator('button[data-object^="terminal:"]')
        .first();
      for (const branch of await terminal.locator('xpath=ancestor::details').all()) {
        if (!(await branch.evaluate((n) => n.open)))
          await branch.locator(':scope > summary').click({ position: { x: 2, y: 12 } });
      }
      await terminal.waitFor({ state: 'visible' });
      assert.equal(await device.locator('svg').getAttribute('data-icon'), 'parts');
      assert.equal(await terminal.locator('svg').getAttribute('data-icon'), 'terminal');
      assert.equal((await device.boundingBox()).height, height);
      assert.equal((await terminal.boundingBox()).height, height);
      const dx =
        (await terminal.locator('svg').boundingBox()).x -
        (await device.locator('svg').boundingBox()).x;
      assert.equal(dx, 16);
      await terminal.focus();
      await p.keyboard.press('Enter');
      await until(async () => (await terminal.getAttribute('aria-pressed')) === 'true');
      assert.equal(await terminal.evaluate((n) => n === document.activeElement), true);
      const colors = await terminal.evaluate((n) => ({
        label: getComputedStyle(n).color,
        glyph: getComputedStyle(n.querySelector('svg')).color,
      }));
      assert.equal(colors.glyph, colors.label);
      await p.getByRole('button', { name: 'Project pages', exact: true }).click();
      await until(
        async () => !(await p.locator('.quick-access [data-action="document.save"]').isDisabled()),
      );
      const pages = p.locator('.tree[data-mode="pages"]');
      const summary = pages.locator('.project-root > summary');
      assert.equal(await summary.locator('svg').getAttribute('data-icon'), 'folder');
      assert.equal((await summary.boundingBox()).height, height);
      assert.equal(
        await pages.locator('button[data-sheet] svg').first().getAttribute('data-icon'),
        'sheet',
      );
      await summary.focus();
      await p.keyboard.press('Enter');
      await until(async () => !(await pages.locator('.project-root').evaluate((n) => n.open)));
      await p.keyboard.press('Enter');
      await until(async () => await pages.locator('.project-root').evaluate((n) => n.open));
      assert.deepEqual(await p.locator('.editor-center').boundingBox(), center);
      await p.screenshot({ path: resolve(root, `target/ui/workbench-${theme}.png`) });
    }
    assert.deepEqual(p.errors, []);
    await p.close();
  });
}
