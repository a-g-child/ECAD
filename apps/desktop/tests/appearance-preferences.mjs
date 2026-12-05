/** Live chrome previews remain outside document state and preserve native radio/input ownership. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { resolve } from 'node:path';
import { menuCommand, clickCommand } from './command-surface.mjs';
export function registerAppearancePreferences({ page, until, root }) {
  const dialog = (p) => p.getByRole('dialog', { name: 'Preferences', exact: true });
  const button = (p, name) => dialog(p).getByRole('button', { name, exact: true });
  const radio = (p, name) => dialog(p).getByRole('radio', { name, exact: true });
  const open = async (p) => {
    await menuCommand(p, 'File', 'workspace.appearance');
    await dialog(p).waitFor();
  };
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
  const theme = (p) => p.locator('html').getAttribute('data-theme');
  const stored = (p) => p.evaluate(() => localStorage.getItem('ecad.appearance.v1'));
  test('drawing sheet styles preview, persist and reverse ink brightness while keeping green ink green', async () => {
    const p = await page();
    const svg = p.locator('svg.drawing');
    const before = await observed(p);
    const originalTheme = await theme(p);
    async function pixels() {
      // Draw known ink samples through the actual canvas compositor at the visible viewport centre.
      const clip = await svg.evaluate(async (node) => {
        const x = Math.round(innerWidth / 2),
          y = Math.round(innerHeight / 2);
        const local = new DOMPoint(x, y).matrixTransform(node.getScreenCTM().inverse());
        const scale = node.getScreenCTM().a;
        const group = document.createElementNS(node.namespaceURI, 'g');
        group.setAttribute('transform', `translate(${local.x} ${local.y}) scale(${1 / scale})`);
        for (const [index, fill] of ['#fff', '#000', '#333', '#004000'].entries()) {
          const rect = document.createElementNS(node.namespaceURI, 'rect');
          if (!index) rect.classList.add('paper-boundary');
          for (const [name, value] of Object.entries({
            x: index * 10,
            width: 10,
            height: 10,
            fill,
          }))
            rect.setAttribute(name, String(value));
          group.append(rect);
        }
        group.id = 'sheet-test-inks';
        node.append(group);
        const { paintDrawingGrid } = await import('/src/shared/drawing/grid.ts');
        const grid = document.createElementNS(node.namespaceURI, 'svg');
        grid.setAttribute('y', '10');
        grid.setAttribute('width', '65');
        grid.setAttribute('height', '10');
        const background = group.firstElementChild.cloneNode();
        background.setAttribute('data-grid-background', '');
        background.setAttribute('width', '65');
        group.append(grid);
        grid.append(background);
        const context = {
          id: 'contrast-probe',
          label: 'Contrast probe',
          spacing: '10000',
          snap: true,
        };
        localStorage.setItem(
          'ecad.editor-grid.v1.contrast-probe',
          JSON.stringify({
            visible: true,
            spacing: context.spacing,
            snap: true,
            style: 'lines',
          }),
        );
        paintDrawingGrid(grid, { x: 0, y: 0, width: 65, height: 10 }, context);
        return { x, y, width: 65, height: 20 };
      });
      const png = await p.screenshot({ clip });
      return p.evaluate(async (data) => {
        document.getElementById('sheet-test-inks').remove();
        const image = new Image();
        image.src = 'data:image/png;base64,' + data;
        await image.decode();
        const canvas = document.createElement('canvas');
        canvas.width = 65;
        canvas.height = 20;
        const ctx = canvas.getContext('2d');
        ctx.drawImage(image, 0, 0, 65, 20);
        const pixel = (x, y) => [...ctx.getImageData(x, y, 1, 1).data].slice(0, 3);
        const paper = pixel(5, 15);
        const difference = (x) => Math.max(...pixel(x, 15).map((c, i) => Math.abs(c - paper[i])));
        const stroke = (x) => Math.max(difference(x - 1), difference(x), difference(x + 1));
        return {
          inks: [5, 15, 25, 35].map((x) => pixel(x, 5)),
          minor: stroke(10),
          major: stroke(50),
        };
      }, png.toString('base64'));
    }
    try {
      await open(p);
      await radio(p, 'Sepia').check();
      assert.equal(await svg.evaluate((n) => getComputedStyle(n).filter), 'saturate(0.78)');
      await button(p, 'Cancel').click();
      assert.equal(await svg.evaluate((n) => getComputedStyle(n).filter), 'none');
      await open(p);
      await radio(p, 'Sepia').check();
      await button(p, 'OK').click();
      const sepia = await pixels();
      const [beige, , , mutedGreen] = sepia.inks;
      assert.ok(beige[0] > beige[1] && beige[1] > beige[2]);
      assert.ok(mutedGreen[0] > 0 && mutedGreen[1] < 64 && mutedGreen[1] > mutedGreen[0]);
      await open(p);
      await radio(p, 'Dark paper').check();
      await button(p, 'OK').click();
      await p.reload();
      await svg.locator('.paper-boundary').first().waitFor();
      assert.equal(await theme(p), originalTheme);
      const dark = await pixels();
      const [paper, white, grey, green] = dark.inks;
      for (const { minor, major } of [sepia, dark]) {
        assert.ok(
          minor >= 18 && major >= minor + 8,
          `Grid contrast against paper: minor ${minor}, major ${major}`,
        );
      }
      assert.deepEqual(paper, [33, 33, 33]);
      assert.deepEqual(white, [255, 255, 255]);
      assert.deepEqual(grey, [204, 204, 204]);
      assert.ok(green[1] > 180 && green[1] > green[0] && green[1] > green[2]);
      const after = await observed(p);
      for (const key of ['scene', 'revision', 'dirty']) assert.deepEqual(after[key], before[key]);
    } finally {
      await p.close();
    }
  });
  test('appearance storage updates other windows without replacing an open local preview', async () => {
    const seed = await page();
    const browser = seed.context().browser();
    await seed.close();
    const shared = await browser.newContext({ viewport: { width: 1360, height: 880 } });
    const p = await shared.newPage();
    const errors = [];
    p.on('pageerror', (error) => errors.push(error.message));
    await p.goto('http://127.0.0.1:1421');
    await p.waitForFunction(() =>
      document.querySelector('.status-message')?.textContent?.startsWith('Ready'),
    );
    await open(p);
    await radio(p, 'Light').check();
    const before = await observed(p);
    const peer = await shared.newPage();
    peer.on('pageerror', (error) => errors.push(error.message));
    await peer.goto('http://127.0.0.1:1421');
    await peer.waitForFunction(() =>
      document.querySelector('.status-message')?.textContent?.startsWith('Ready'),
    );
    await peer.evaluate(() =>
      localStorage.setItem(
        'ecad.appearance.v1',
        JSON.stringify({ version: 2, theme: 'dark', density: 'comfortable', palette: 'kiln' }),
      ),
    );
    assert.equal(await theme(p), 'light');
    await button(p, 'Cancel').click();
    await until(async () => (await theme(p)) === 'dark');
    assert.equal(await p.locator('html').getAttribute('data-density'), 'comfortable');
    assert.equal(await p.locator('html').getAttribute('data-palette'), 'kiln');
    assert.deepEqual((await observed(p)).revision, before.revision);
    assert.deepEqual(errors, []);
    await peer.close();
    await p.close();
    await shared.close();
  });
  test('appearance previews cancel and apply coherently, persist and preserve sheet drafts and drawing colours', async () => {
    const p = await page();
    await p.emulateMedia({ colorScheme: 'light' });
    await p.locator('.tree-item[data-object="label:00000000000000000000000000000001"]').click();
    const font = p.getByRole('textbox', { name: 'Font family', exact: true }),
      original = await font.inputValue();
    await font.fill('Appearance keeps this draft');
    await until(async () => !!(await observed(p)).inspector_pending);
    const before = await observed(p),
      bounds = await p.locator('.editor-center').boundingBox();
    const ink = await p.locator('svg.drawing text.ink').first().getAttribute('fill');
    await open(p);
    await radio(p, 'Dark').focus();
    await p.keyboard.press('Space');
    await radio(p, 'Comfortable').check();
    assert.equal(await theme(p), 'dark');
    assert.equal(await stored(p), null);
    assert.equal(await p.locator('html').getAttribute('data-density'), 'comfortable');
    assert.deepEqual(await p.locator('.editor-center').boundingBox(), bounds);
    assert.equal(await p.locator('svg.drawing text.ink').first().getAttribute('fill'), ink);
    await p.screenshot({ path: resolve(root, 'target/ui/appearance-dark.png') });
    await p.keyboard.press('Escape');
    assert.equal(await theme(p), 'light');
    assert.equal(await stored(p), null);
    await open(p);
    await radio(p, 'Dark').check();
    await button(p, 'Apply').click();
    assert.equal(await dialog(p).isVisible(), true);
    assert.match(await stored(p), /dark/);
    await radio(p, 'Light').check();
    await button(p, 'Cancel').click();
    assert.equal(await theme(p), 'dark');
    assert.equal(await font.inputValue(), 'Appearance keeps this draft');
    const after = await observed(p);
    for (const f of ['revision', 'scene', 'inspector_pending', 'dirty'])
      assert.deepEqual(after[f], before[f]);
    await font.press('Escape');
    await until(async () => !(await observed(p)).inspector_pending);
    assert.equal(await font.inputValue(), original);
    await p.reload();
    await p.waitForFunction(() =>
      document.querySelector('.status-message')?.textContent?.startsWith('Ready'),
    );
    assert.equal(await theme(p), 'dark');
    await open(p);
    await radio(p, 'System').check();
    await button(p, 'OK').click();
    await p.emulateMedia({ colorScheme: 'light' });
    await until(async () => (await theme(p)) === 'light');
    await p.emulateMedia({ colorScheme: 'dark' });
    await until(async () => (await theme(p)) === 'dark');
    assert.deepEqual(p.errors, []);
    await p.close();
  });
  test('appearance preference recovery retains unsupported data until explicit reset and reports failed writes', async () => {
    const p = await page();
    for (const raw of [
      '{bad',
      '{"version":2,"theme":"dark","density":"compact"}',
      '{"version":1,"theme":"other","density":"compact"}',
      '{"version":2,"theme":"dark","density":"compact","palette":"unknown"}',
    ]) {
      await p.evaluate((raw) => localStorage.setItem('ecad.appearance.v1', raw), raw);
      await p.reload();
      await p.waitForFunction(() =>
        document.querySelector('.status-message')?.textContent?.startsWith('Ready'),
      );
      await open(p);
      assert.match(await dialog(p).innerText(), /retained/);
      await radio(p, 'Dark').check();
      await button(p, 'Apply').click();
      assert.equal(await stored(p), raw);
      await button(p, 'Reset appearance').click();
      await button(p, 'Cancel').click();
      assert.equal(await stored(p), raw);
      assert.equal(await theme(p), 'dark');
      await open(p);
      await button(p, 'Reset appearance').click();
      await button(p, 'OK').click();
      assert.deepEqual(JSON.parse(await stored(p)), {
        version: 3,
        sheet: 'white',
        palette: 'charcoal',
        theme: 'system',
        density: 'compact',
      });
    }
    await p.evaluate(() => {
      const original = Storage.prototype.setItem;
      Storage.prototype.setItem = function (k, v) {
        if (k === 'ecad.appearance.v1') throw new DOMException('Full', 'QuotaExceededError');
        return original.call(this, k, v);
      };
    });
    await open(p);
    await radio(p, 'Dark').check();
    await button(p, 'Apply').click();
    assert.match(await dialog(p).innerText(), /session only/);
    await button(p, 'Cancel').click();
    assert.equal(await theme(p), 'dark');
    assert.deepEqual(p.errors, []);
    await p.close();
  });
  test('compact grid uses native segmented choices, validates drafts and shares appearance with definition editors', async () => {
    const p = await page();
    const before = await observed(p);
    await open(p);
    await radio(p, 'Dark').check();
    await button(p, 'OK').click();
    await p.setViewportSize({ width: 960, height: 640 });
    const toggle = p.locator('.statusbar [data-action="drawing.grid.toggle"]');
    await toggle.click({ button: 'right' });
    const grid = p.getByRole('dialog', { name: 'Drawing grid settings', exact: true });
    await grid.waitFor();
    assert.ok((await grid.boundingBox()).width <= 380);
    assert.equal(
      await grid.getByRole('combobox', { name: 'Grid appearance', exact: true }).count(),
      0,
    );
    const dots = grid.getByRole('radio', { name: 'Dots', exact: true }),
      lines = grid.getByRole('radio', { name: 'Lines', exact: true });
    await dots.check();
    await dots.focus();
    await p.keyboard.press('ArrowRight');
    assert.equal(await lines.isChecked(), true);
    const spacing = grid.getByRole('textbox', { name: /Grid spacing/ });
    await spacing.fill('0');
    await grid.getByRole('button', { name: 'Apply grid settings', exact: true }).click();
    assert.equal(await grid.isVisible(), true);
    assert.match(await grid.getByRole('alert').innerText(), /Enter spacing/);
    await spacing.fill('2 mm');
    await p.screenshot({ path: resolve(root, 'target/ui/grid-compact-dark.png') });
    await grid.getByRole('button', { name: 'Apply grid settings', exact: true }).click();
    await grid.waitFor({ state: 'hidden' });
    assert.deepEqual((await observed(p)).revision, before.revision);
    await p.getByRole('tab', { name: 'Library', exact: true }).click();
    await clickCommand(p, 'Drawing templates');
    const template = p.getByRole('tabpanel', { name: 'Template', exact: true });
    await template.waitFor();
    await open(p);
    await radio(p, 'Light').check();
    await button(p, 'Cancel').click();
    assert.equal(await theme(p), 'dark');
    await clickCommand(p, 'Close template editor', template);
    assert.deepEqual(p.errors, []);
    await p.close();
  });
}
