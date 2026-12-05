/** Palettes and bottom pills keep real document state and accessible contrast. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { resolve } from 'node:path';
import { menuCommand } from './command-surface.mjs';

export function registerThemePalettes({ page, until, root }) {
  const ready = (p) =>
    p.waitForFunction(() =>
      document.querySelector('.status-message')?.textContent?.startsWith('Ready'),
    );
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
  const prefs = (p) => p.getByRole('dialog', { name: 'Preferences', exact: true });
  const choose = (p, label) => prefs(p).getByRole('radio', { name: label, exact: true }).check();

  test('theme palettes preview all palette variants with readable chrome and bottom editor pills', async () => {
    const p = await page();
    try {
      await p.locator('.tree-item[data-object="label:00000000000000000000000000000001"]').click();
      await until(
        async () => !(await p.locator('.quick-access [data-action="document.save"]').isDisabled()),
      );
      const before = await snapshot(p);
      const inks = await p
        .locator('svg.drawing .ink')
        .evaluateAll((nodes) =>
          nodes.map((n) => [n.getAttribute('stroke'), n.getAttribute('fill')]),
        );
      for (const width of [1360, 960]) {
        await p.setViewportSize({ width, height: width === 960 ? 640 : 880 });
        const center = await p.locator('.editor-center').boundingBox();
        for (const mode of ['Light', 'Dark']) {
          for (const palette of [
            'Charcoal',
            'Prism',
            'Verdant',
            'Harbour',
            'Kiln',
            'Cobalt',
            'Tangerine',
            'Teal',
            'Tomato',
          ]) {
            await menuCommand(p, 'File', 'workspace.appearance');
            await choose(p, mode);
            await choose(p, palette);
            await choose(p, mode === 'Light' ? 'Compact' : 'Comfortable');
            await prefs(p).getByRole('button', { name: 'OK', exact: true }).click();
            assert.equal(
              await p.locator('html').getAttribute('data-palette'),
              palette.toLowerCase(),
            );
            assert.deepEqual(await p.locator('.editor-center').boundingBox(), center);
            const ratios = await p.evaluate(() => {
              const style = getComputedStyle(document.documentElement);
              const colour = (key) => style.getPropertyValue(key).trim();
              const luminance = (hex) => {
                const channels = hex
                  .slice(1)
                  .match(/../g)
                  .map((x) => parseInt(x, 16) / 255)
                  .map((x) => (x <= 0.04045 ? x / 12.92 : ((x + 0.055) / 1.055) ** 2.4));
                return channels[0] * 0.2126 + channels[1] * 0.7152 + channels[2] * 0.0722;
              };
              const ratio = (a, b) => {
                const x = luminance(colour(a)),
                  y = luminance(colour(b));
                return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
              };
              return [
                ['body', ratio('--text', '--panel'), 4.5],
                ['muted', ratio('--muted', '--panel'), 4.5],
                ['selection', ratio('--selection-text', '--selection'), 4.5],
                ['primary', ratio('--accent-ink', '--accent-solid'), 4.5],
                ...['sheet', 'template', 'symbol'].map((kind) => [
                  kind,
                  ratio(`--${kind}-accent`, `--${kind}-soft`),
                  3,
                ]),
              ];
            });
            for (const [role, ratio, minimum] of ratios)
              assert.ok(ratio >= minimum, `${palette}/${mode} ${role}: ${ratio}`);
            const selectedInk = await p.evaluate(() => {
              const hex = getComputedStyle(document.documentElement)
                .getPropertyValue('--selection-text')
                .trim();
              return `rgb(${hex
                .slice(1)
                .match(/../g)
                .map((x) => parseInt(x, 16))
                .join(', ')})`;
            });
            for (const selector of [
              '.tree-item.selected',
              '.tree-item.selected .tree-icon',
              '.tool.active .icon',
              '.ribbon-tab[aria-selected="true"]',
              '.editor-tab.active',
              '.editor-tab.active .editor-tab-icon',
            ]) {
              const node = p.locator(selector).first();
              assert.equal(
                await node.evaluate((n) => getComputedStyle(n).color),
                selectedInk,
                selector,
              );
            }
            const selectedRow = p.locator('.tree-item.selected').first();
            const fill = await selectedRow.evaluate((n) => getComputedStyle(n).backgroundColor);
            await selectedRow.hover();
            assert.equal(
              await selectedRow.evaluate((n) => getComputedStyle(n).backgroundColor),
              fill,
            );
            const strip = await p.locator('.drawing-tabs').boundingBox();
            assert.ok(strip.y > center.y);
            assert.ok(strip.y + strip.height <= center.y + center.height);
            assert.equal(
              await p.locator('.workspace').evaluate((n) => n.scrollWidth > n.clientWidth),
              false,
            );
            assert.equal((await p.locator('.ribbon').boundingBox()).height, 96);
            if (width === 960)
              await p.screenshot({
                path: resolve(
                  root,
                  `target/ui/palette-${palette.toLowerCase()}-${mode.toLowerCase()}.png`,
                ),
              });
          }
        }
      }
      const after = await snapshot(p);
      for (const key of ['revision', 'scene', 'dirty']) assert.deepEqual(after[key], before[key]);
      assert.deepEqual(
        await p
          .locator('svg.drawing .ink')
          .evaluateAll((nodes) =>
            nodes.map((n) => [n.getAttribute('stroke'), n.getAttribute('fill')]),
          ),
        inks,
      );
      await p.reload();
      await ready(p);
      assert.equal(await p.locator('html').getAttribute('data-palette'), 'tomato');
      assert.equal(await p.locator('html').getAttribute('data-theme'), 'dark');
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
    }
  });

  test('theme palettes migrate legacy choices on apply and cancel to the latest applied palette', async () => {
    const p = await page();
    try {
      const legacy = JSON.stringify({ version: 1, theme: 'dark', density: 'comfortable' });
      await p.evaluate((raw) => localStorage.setItem('ecad.appearance.v1', raw), legacy);
      await p.reload();
      await ready(p);
      assert.equal(await p.locator('html').getAttribute('data-palette'), 'verdant');
      await menuCommand(p, 'File', 'workspace.appearance');
      await choose(p, 'Harbour');
      await prefs(p).getByRole('button', { name: 'Cancel', exact: true }).click();
      assert.equal(await p.evaluate(() => localStorage.getItem('ecad.appearance.v1')), legacy);
      assert.equal(await p.locator('html').getAttribute('data-palette'), 'verdant');
      await menuCommand(p, 'File', 'workspace.appearance');
      await choose(p, 'Harbour');
      await prefs(p).getByRole('button', { name: 'Apply', exact: true }).click();
      assert.deepEqual(
        await p.evaluate(() => JSON.parse(localStorage.getItem('ecad.appearance.v1'))),
        { version: 3, theme: 'dark', density: 'comfortable', palette: 'harbour', sheet: 'white' },
      );
      await choose(p, 'Kiln');
      await prefs(p).getByRole('button', { name: 'Cancel', exact: true }).click();
      assert.equal(await p.locator('html').getAttribute('data-palette'), 'harbour');
      await menuCommand(p, 'File', 'workspace.appearance');
      await prefs(p).getByRole('button', { name: 'Reset appearance', exact: true }).click();
      await prefs(p).getByRole('button', { name: 'Cancel', exact: true }).click();
      assert.equal(await p.locator('html').getAttribute('data-palette'), 'harbour');
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
    }
  });
}
