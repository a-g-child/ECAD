import { choosePlacementSymbol } from './symbol-fixture.mjs';
import { automaticForm } from './automatic-form.mjs';
/** Pointer focus gaps and compact review framing reproduce the reported native failures. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { resolve } from 'node:path';
import { clickCommand, menuCommand } from './command-surface.mjs';
import { assertDialogPresentation } from './dialog-presentation.mjs';

export function registerDialogReliability({ page, until, root, project, replaceProject }) {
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
  test('symbol placement keeps native Enter and mapping evidence across compact and comfortable narrow dialogs', async () => {
    const p = await page({ electrical: false });
    try {
      const before = await observed(p);
      for (const [density, theme, width] of [
        ['Compact', 'Light', 960],
        ['Comfortable', 'Dark', 480],
      ]) {
        await p.setViewportSize({ width: 960, height: 640 });
        await menuCommand(p, 'File', 'workspace.appearance');
        const prefs = p.getByRole('dialog', { name: 'Preferences', exact: true });
        await prefs.getByRole('radio', { name: density, exact: true }).check();
        await prefs.getByRole('radio', { name: theme, exact: true }).check();
        await prefs.getByRole('button', { name: 'OK', exact: true }).click();
        await p.getByRole('tab', { name: 'Drawing', exact: true }).click();
        await p.getByRole('button', { name: 'Place symbol', exact: true }).click();
        await choosePlacementSymbol(p, undefined, { showMapping: false });
        const d = p
          .getByRole('dialog', { name: 'Place symbol', exact: true })
          .and(p.locator('dialog'));
        await d.waitFor();
        await p.setViewportSize({ width, height: 640 });
        const x = d.getByRole('textbox', { name: 'Origin X', exact: true });
        assert.equal(await d.locator('.symbol-body-preview').isVisible(), false);
        await d.locator('.symbol-placement-details summary').click();
        await x.fill('invalid');
        await d.getByRole('button', { name: 'Place device', exact: true }).click();
        await until(async () => !!(await d.getByRole('alert').innerText()));
        await assertDialogPresentation(p, d, 'Place with pointer', '.metadata-fields');
        assert.equal(
          await d.locator('.symbol-bindings legend').innerText(),
          'Pin-to-terminal mapping',
        );
        assert.equal(
          await d
            .locator('.symbol-body-preview figcaption')
            .evaluate((n) => getComputedStyle(n).color),
          await d.locator('.symbol-body-preview').evaluate((n) => getComputedStyle(n).color),
        );
        await p.screenshot({
          path: resolve(root, `target/ui/symbol-placement-${density.toLowerCase()}.png`),
        });
        await x.fill('0');
        await d.getByRole('textbox', { name: 'Designation', exact: true }).fill('-STYLE-PREVIEW');
        await x.press('Enter');
        await d.waitFor({ state: 'hidden' });
        await p.locator('.symbol-bar').waitFor();
        await p.keyboard.press('Escape');
        await p.locator('.symbol-bar').waitFor({ state: 'hidden' });
        await ready(p);
      }
      for (const key of ['revision', 'dirty', 'scene'])
        assert.deepEqual((await observed(p))[key], before[key]);
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
    }
  });
  test('project form dialogs retain native controls with fixed actions and bounded scrolling in both densities', async () => {
    const p = await page();
    try {
      await p.setViewportSize({ width: 960, height: 640 });
      await p.getByRole('tab', { name: 'Drawing', exact: true }).click();
      const before = await observed(p);
      for (const density of ['Compact', 'Comfortable']) {
        await menuCommand(p, 'File', 'workspace.appearance');
        const prefs = p.getByRole('dialog', { name: 'Preferences', exact: true });
        await prefs
          .getByRole('radio', { name: density === 'Compact' ? 'Light' : 'Dark', exact: true })
          .check();
        await prefs.getByRole('radio', { name: density, exact: true }).check();
        await prefs.getByRole('button', { name: 'OK', exact: true }).click();
        for (const [name, primary, close, scroll] of [
          ['Project properties', 'Apply properties', 'Cancel', '.metadata-fields'],
          ['Company / contact profiles', 'Apply import', 'Close', '.metadata-fields'],
          ['Drawing defaults', 'Apply defaults', 'Cancel', '.review-dialog-body'],
          ['Sheets and paper', 'Apply sheet', 'Close', '.sheet-fields'],
        ]) {
          if (name === 'Project properties') await menuCommand(p, 'File', 'document.metadata.edit');
          else if (name === 'Company / contact profiles')
            await menuCommand(p, 'File', 'workspace.profiles');
          else
            await clickCommand(
              p,
              name === 'Drawing defaults' ? 'Drawing defaults and styles' : name,
            );
          const d = p.getByRole('dialog', { name, exact: true });
          await d.waitFor();
          const frame = await d.boundingBox();
          assert.ok(
            frame.x >= 0 &&
              frame.y >= 0 &&
              frame.x + frame.width <= 960 &&
              frame.y + frame.height <= 640,
          );
          const footer = d.locator('.settings-footer');
          const position = await footer.boundingBox();
          assert.equal(await footer.locator('button').last().innerText(), primary);
          assert.equal(
            await d
              .getByRole('button', { name: primary, exact: true })
              .evaluate((n) => n.form !== null && n.form === n.closest('form')),
            true,
          );
          await d.locator(scroll).evaluate((n) => {
            n.scrollTop = n.scrollHeight;
          });
          assert.deepEqual(await footer.boundingBox(), position);
          assert.equal(await d.evaluate((n) => n.scrollWidth > n.clientWidth), false);
          if (name === 'Project properties') {
            assert.equal(await d.locator(scroll).evaluate((n) => n.scrollTop > 0), true);
            const company = d.getByRole('textbox', { name: 'Company name', exact: true });
            await company.fill('Uncommitted company');
            await company.press('End');
            await company.press('Enter');
            await company.press('x');
            assert.equal(await company.inputValue(), 'Uncommitted company\nx');
            assert.equal(await d.isVisible(), true);
          }
          if (name === 'Drawing defaults') {
            await d
              .getByRole('textbox', { name: 'Default stroke width (µm)', exact: true })
              .fill('invalid');
            await d.getByRole('button', { name: primary, exact: true }).click();
            const feedback = d.getByRole('alert');
            await until(async () => !!(await feedback.innerText()));
            const e = await feedback.boundingBox();
            assert.ok(e.y >= frame.y && e.y + e.height <= (await footer.boundingBox()).y);
          }
          if (name === 'Sheets and paper') {
            assert.equal(
              await d.getByRole('group', { name: 'Sheet management' }).getByRole('button').count(),
              4,
            );
            assert.ok((await d.locator('.sheet-draft-preview').boundingBox()).height > 100);
            await until(
              async () =>
                !(await d.getByRole('button', { name: primary, exact: true }).isDisabled()),
            );
            await p.setViewportSize({ width: 480, height: 640 });
            const narrowFooter = await footer.boundingBox();
            assert.equal(await d.evaluate((n) => n.scrollWidth > n.clientWidth), false);
            const scrolling = d.locator('.review-dialog-body');
            await scrolling.evaluate((n) => {
              n.scrollTop = n.scrollHeight;
            });
            assert.deepEqual(await footer.boundingBox(), narrowFooter);
            assert.ok((await d.locator('.sheet-draft-preview').boundingBox()).height >= 200);
            await p.screenshot({
              path: resolve(root, `target/ui/form-sheets-narrow-${density.toLowerCase()}.png`),
            });
            await p.setViewportSize({ width: 960, height: 640 });
            await d.locator('.sheet-fields').evaluate((n) => {
              n.scrollTop = 0;
            });
          }
          await p.screenshot({
            path: resolve(
              root,
              `target/ui/form-${name.split(' ')[0].toLowerCase()}-${density.toLowerCase()}.png`,
            ),
          });
          await d.getByRole('button', { name: close, exact: true }).click();
          await d.waitFor({ state: 'hidden' });
          await ready(p);
        }
      }
      for (const key of ['revision', 'dirty', 'scene'])
        assert.deepEqual((await observed(p))[key], before[key]);
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
    }
  });
  test('menu pointer activation survives an empty focus gap on repeated Preferences and File commands', async () => {
    const p = await page();
    try {
      const before = await observed(p);
      for (const [label, action, name] of [
        ['File', 'workspace.appearance', 'Preferences'],
        ['File', 'document.new', 'New project'],
        ['File', 'workspace.appearance', 'Preferences'],
      ]) {
        const menu = p
          .locator('.menubar .menu')
          .filter({ has: p.locator('summary', { hasText: new RegExp(`^${label}$`) }) });
        await menu.locator('summary').focus();
        await menu.locator('summary').click();
        const command = menu.locator(`[data-action="${action}"]`);
        await command.evaluate((n) =>
          n.addEventListener(
            'mousedown',
            (e) => {
              e.preventDefault();
              document.activeElement?.blur();
            },
            { once: true },
          ),
        );
        const b = await command.boundingBox();
        await p.mouse.move(b.x + b.width / 2, b.y + b.height / 2);
        await p.mouse.down();
        await p.waitForTimeout(100);
        assert.equal(await menu.evaluate((n) => n.open), true);
        await p.mouse.up();
        const d = p.getByRole('dialog', { name, exact: true });
        await d.waitFor();
        await d.getByRole('button', { name: 'Cancel', exact: true }).click();
        await d.waitFor({ state: 'hidden' });
        await ready(p);
      }
      await p.setViewportSize({ width: 960, height: 640 });
      await menuCommand(p, 'Edit', 'project.junctions.create');
      const junction = p.getByRole('dialog', { name: 'Create junction or splice', exact: true });
      await junction.waitFor();
      await p.screenshot({ path: resolve(root, 'target/ui/junction-review-empty.png') });
      await junction.getByRole('button', { name: 'Cancel', exact: true }).click();
      await junction.waitFor({ state: 'hidden' });
      await ready(p);
      assert.deepEqual((await observed(p)).revision, before.revision);
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
    }
  });

  test('engineering dialogs share compact framing with scrollable evidence visible errors and fixed actions', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const seeded = structuredClone(original);
    for (let i = 0; i < 24; i++)
      seeded.conductors.push({
        id: BigInt(0xd85000 + i)
          .toString(16)
          .padStart(32, '0'),
        a: null,
        b: null,
      });
    seeded.conductors.sort((a, b) => a.id.localeCompare(b.id));
    await replaceProject(seeded);
    const p = await page();
    try {
      await p.setViewportSize({ width: 960, height: 640 });
      const before = await observed(p);
      for (const density of ['compact', 'comfortable']) {
        if (density === 'comfortable') {
          await menuCommand(p, 'File', 'workspace.appearance');
          const prefs = p.getByRole('dialog', { name: 'Preferences', exact: true });
          await prefs.getByRole('radio', { name: 'Dark', exact: true }).check();
          await prefs.getByRole('radio', { name: 'Comfortable', exact: true }).check();
          await prefs.getByRole('button', { name: 'OK', exact: true }).click();
        }
        for (const [action, name] of [
          ['project.junctions.create', 'Create junction or splice'],
          ['project.cables.edit', 'Cables and cores'],
          ['project.terminal_bridges.edit', 'Terminal bridges'],
        ]) {
          await menuCommand(p, 'Edit', action);
          const d = p.getByRole('dialog', { name, exact: true });
          await d.waitFor();
          const bounds = await d.boundingBox();
          assert.ok(bounds.width <= 680 && bounds.y >= 0 && bounds.y + bounds.height <= 640);
          assert.equal(await d.locator(':scope > .settings-header h2').innerText(), name);
          const footer = d.locator(':scope > .settings-footer');
          const position = await footer.boundingBox();
          const body = d.locator('.review-dialog-body');
          await body.evaluate((n) => {
            n.scrollTop = n.scrollHeight;
          });
          assert.deepEqual(await footer.boundingBox(), position);
          assert.equal(await d.evaluate((n) => n.scrollWidth > n.clientWidth), false);
          assert.equal(await footer.locator('button').last().getAttribute('class'), 'primary');
          if (action === 'project.junctions.create') {
            assert.equal(await body.evaluate((n) => n.scrollHeight > n.clientHeight), true);
            await d.getByRole('textbox', { name: 'Designation', exact: true }).fill('');
            await automaticForm(d);
            const error = d.locator(':scope > [role="alert"]');
            await until(async () => !!(await error.innerText()));
            const e = await error.boundingBox();
            assert.ok(e.y >= bounds.y && e.y + e.height <= position.y);
            await p.screenshot({
              path: resolve(root, `target/ui/junction-compact-${density}.png`),
            });
          }
          await d.getByRole('button', { name: 'Cancel', exact: true }).click();
          await d.waitFor({ state: 'hidden' });
          await ready(p);
        }
      }
      for (const f of ['revision', 'dirty', 'scene'])
        assert.deepEqual((await observed(p))[f], before[f]);
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
}
