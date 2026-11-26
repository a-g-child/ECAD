import { clickCommand, commandControl } from './command-surface.mjs';
/** Shared inspector structure, retained workspace state and captured field behaviour. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { resolve } from 'node:path';

export function registerInspectorSectionTests({ page, button, until, pressAction, root }) {
  const label = 'label:00000000000000000000000000000001';
  const route = 'route:00000000000000000000000000000001';
  const sections = (inspector) =>
    inspector
      .locator('.property-section')
      .evaluateAll((nodes) =>
        nodes
          .filter((node) => node.checkVisibility())
          .map((node) => node.getAttribute('aria-label')),
      );
  const ready = (p) => until(async () => !(await button(p, 'Save project').isDisabled()));

  test('sheet inspector groups applicable fields, retains sections across tabs and protects composed and invalid edits', async () => {
    const p = await page();
    const inspector = p.locator('.sheet-inspector');
    const section = (id) => inspector.locator(`[data-section="sheet-${id}"]`);
    await p.locator(`.tree-item[data-object="${label}"]`).click();
    await until(async () => (await inspector.locator('.property-section').count()) === 4);
    assert.deepEqual(await sections(inspector), [
      'Content',
      'Appearance',
      'Geometry',
      'Advanced properties',
    ]);
    assert.equal(
      await section('content').getByRole('textbox', { name: 'Text', exact: true }).count(),
      1,
    );
    assert.equal(await section('appearance').locator('.font-palette').count(), 1);
    assert.equal(
      await section('geometry').locator('[data-property="drawing_position"]').count(),
      1,
    );
    assert.equal(await section('advanced').getAttribute('open'), null);
    const x = section('geometry').getByRole('spinbutton', { name: /^X / });
    const y = section('geometry').getByRole('spinbutton', { name: /^Y / });
    const yBefore = await y.inputValue();
    const xBefore = await x.inputValue();
    await x.press('ArrowUp');
    await x.press('ArrowUp');
    await x.press('Enter');
    await until(
      async () =>
        (await x.inputValue()) !== xBefore && !(await button(p, 'Save project').isDisabled()),
    );
    assert.equal(await y.inputValue(), yBefore);
    await pressAction(p, 'Undo', 'Undo complete');
    assert.equal(await x.inputValue(), xBefore);
    await section('geometry').locator('summary').click();
    const font = inspector.getByRole('textbox', { name: 'Font family', exact: true });
    const original = await font.inputValue();
    await font.dispatchEvent('compositionstart');
    await font.fill('monospace');
    await font.press('Control+Enter');
    assert.equal(
      await p.locator(`svg.drawing [data-object="${label}"] text.ink`).getAttribute('font-family'),
      original,
    );
    await font.dispatchEvent('compositionend');
    await font.press('Control+Enter');
    await until(
      async () =>
        (await p
          .locator(`svg.drawing [data-object="${label}"] text.ink`)
          .getAttribute('font-family')) === 'monospace',
    );
    await ready(p);
    assert.equal(await section('geometry').getAttribute('open'), null);
    await pressAction(p, 'Undo', 'Undo complete');
    assert.equal(await font.inputValue(), original);
    assert.equal(await section('geometry').getAttribute('open'), null);
    // Pane collapse remains presentation only and retains uncommitted exact input.
    await font.fill('Retained inspector draft');
    await button(p, 'Collapse properties pane').click();
    await ready(p);
    await button(p, 'Expand properties pane').click();
    await ready(p);
    assert.equal(await font.inputValue(), 'Retained inspector draft');
    await font.press('Escape');
    await until(async () => (await font.inputValue()) === original);
    await p.setViewportSize({ width: 960, height: 640 });
    assert.equal(await inspector.evaluate((node) => node.scrollWidth > node.clientWidth), false);
    const retainedScroll = await inspector.evaluate((node) => {
      node.scrollTop = 80;
      return node.scrollTop;
    });
    await p.getByRole('tab', { name: 'Library', exact: true }).click();
    await button(p, 'Drawing templates').click();
    await p.getByRole('region', { name: 'Drawing template editor', exact: true }).waitFor();
    await p.getByRole('tablist', { name: 'Open visual editors' }).getByRole('tab').first().click();
    await p.getByRole('region', { name: 'Drawing sheet editor', exact: true }).waitFor();
    await ready(p);
    assert.equal(await section('geometry').getAttribute('open'), null);
    assert.equal(await inspector.evaluate((node) => node.scrollTop), retainedScroll);
    assert.equal(
      await inspector.getByRole('textbox', { name: 'Font family', exact: true }).inputValue(),
      original,
    );
    await inspector.evaluate((node) => {
      node.scrollTop = 0;
    });
    await p.screenshot({ path: resolve(root, 'target/ui/inspector-sheet.png') });
    await p.setViewportSize({ width: 1360, height: 880 });
    await p.locator(`.tree-item[data-object="${route}"]`).click();
    await until(
      async () => (await inspector.locator('[data-property="stroke_width"] input').count()) === 1,
    );
    assert.deepEqual(await sections(inspector), ['Appearance', 'Geometry', 'Object']);
    const width = inspector.locator('[data-property="stroke_width"] input');
    await width.fill('0');
    await width.press('Enter');
    await until(async () =>
      (await p.locator('.status-message').getAttribute('class')).includes('error'),
    );
    assert.equal(await width.inputValue(), '0');
    assert.equal(await width.evaluate((node) => document.activeElement === node), true);
    await width.press('Escape');
    await until(async () => (await width.inputValue()) !== '0');
    assert.deepEqual(p.errors, []);
    await p.close();
  });

  test('selected template text uses Content Appearance Geometry and Object with persistent sections and invalid-field recovery', async () => {
    const p = await page({ electrical: false });
    await p.getByRole('tab', { name: 'Library', exact: true }).click();
    await button(p, 'Drawing templates').click();
    const editor = p.getByRole('region', { name: 'Drawing template editor', exact: true });
    const ribbon = p.getByRole('tabpanel', { name: 'Template', exact: true });
    const idle = () =>
      until(
        async () =>
          !(await ribbon
            .getByRole('button', { name: 'Draw template text', exact: true })
            .isDisabled()),
      );
    await editor.waitFor();
    await idle();
    await clickCommand(p, 'New template', ribbon);
    await idle();
    await clickCommand(p, 'Template text and graphics', ribbon);
    await idle();
    await editor.getByRole('button', { name: 'Add text', exact: true }).click();
    await editor.getByRole('button', { name: 'Apply properties', exact: true }).click();
    await idle();
    await editor.getByRole('button', { name: 'Artwork 1 · text', exact: true }).click();
    await idle();
    const artwork = editor.locator('.artwork-selection');
    assert.deepEqual(await sections(artwork), ['Content', 'Appearance', 'Geometry', 'Object']);
    assert.equal(await artwork.locator('.font-palette').count(), 1);
    const geometry = artwork.locator('[data-section="artwork-geometry"]');
    await geometry.locator('summary').click();
    const text = artwork.getByRole('textbox', { name: 'Text and variables', exact: true });
    await text.fill('Shared inspector text');
    await text.press('Control+Enter');
    await idle();
    assert.equal(await geometry.getAttribute('open'), null);
    await geometry.locator('summary').click();
    const x = artwork.getByRole('textbox', { name: 'Artwork X (µm)', exact: true });
    await x.fill('-1');
    await x.press('Enter');
    await until(async () => (await editor.getByRole('alert').textContent()).length > 0);
    assert.equal(await x.inputValue(), '-1');
    assert.equal(await x.evaluate((node) => document.activeElement === node), true);
    await x.press('Escape');
    await idle();
    assert.notEqual(await x.inputValue(), '-1');
    await p.screenshot({ path: resolve(root, 'target/ui/inspector-artwork.png') });
    await clickCommand(p, 'Discard template draft', ribbon);
    await editor.waitFor({ state: 'hidden' });
    assert.deepEqual(p.errors, []);
    await p.close();
  });
}
