/** Real bridge and SVG stacking exercise the complete registered picker handoff. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
async function overlaps(p, button, until) {
  for (let index = 0; index < 2; index++) {
    await p.locator('.canvas').focus();
    await p.keyboard.press('t');
    await p.getByRole('textbox', { name: 'Annotation text', exact: true }).fill('Overlapping text');
    await p.getByRole('textbox', { name: 'Annotation X (µm)', exact: true }).fill('10000');
    await p.getByRole('textbox', { name: 'Annotation Y (µm)', exact: true }).fill('-20000');
    await until(async () => !(await button(p, 'Apply').isDisabled()));
    const placed = await p
      .locator('svg.drawing .move-preview[data-object^="label:"]')
      .getAttribute('data-object');
    await button(p, 'Apply').click();
    await until(
      async () => (await p.locator(`svg.drawing .selected[data-object="${placed}"]`).count()) === 1,
    );
    await until(
      async () =>
        !(await p.getByRole('button', { name: 'Save project', exact: true }).isDisabled()),
    );
  }
  await p.locator('.canvas').focus();
  // A key press does not await the Rust reply/effect. Opening the menu during Fit
  // correctly expires its captured camera, so wait for that response and busy release.
  const fitted = p.waitForResponse((response) => {
    if (!response.url().endsWith('/bridge') || response.request().method() !== 'POST') return false;
    const request = response.request().postDataJSON();
    return request.type === 'key' && request.key === 'f';
  });
  await p.keyboard.press('f');
  await fitted;
  await until(
    async () => await p.getByRole('button', { name: 'Save project', exact: true }).isEnabled(),
  );
  const objects = p
    .locator('svg.drawing [data-object^="label:"]')
    .filter({ hasText: 'Overlapping text' });
  assert.equal(await objects.count(), 2);
  return objects;
}
export function registerObjectPicking({ page, button, until, project, replaceProject }) {
  test('overlapping text candidates preview exact identities and cancel without edits', async () => {
    const originalProject = JSON.parse(await readFile(project(), 'utf8'));
    const p = await page();
    try {
      // Force the Fit-response race: keyboard delivery finishes before the camera effect.
      await p.route('**/bridge', async (route) => {
        const request = route.request().postDataJSON();
        if (request.type === 'key' && request.key === 'f') {
          const response = await route.fetch();
          await new Promise((resolve) => setTimeout(resolve, 150));
          await route.fulfill({ response });
        } else await route.continue();
      });
      const objects = await overlaps(p, button, until);
      await p.unrouteAll({ behavior: 'wait' });
      const before = await p.locator('svg.drawing').getAttribute('viewBox');
      // Fit expires any old pointer location; start from the selected object using only keys.
      await p.locator('.canvas').press('Shift+F10');
      const keyboardMenu = p.getByRole('dialog', { name: 'Drawing object actions', exact: true });
      const keyboardCommand = keyboardMenu.getByRole('button', {
        name: 'Select other…',
        exact: true,
      });
      await until(async () => await keyboardCommand.isEnabled());
      await keyboardCommand.focus();
      await p.keyboard.press('Enter');
      const keyboardPicker = p.getByRole('dialog', {
        name: 'Select other drawing object',
        exact: true,
      });
      await keyboardPicker.waitFor();
      assert.equal(await keyboardPicker.locator('button[data-candidate]').count(), 2);
      await p.keyboard.press('Escape');
      await keyboardPicker.waitFor({ state: 'hidden' });
      await p.locator('.canvas').focus();
      await p.keyboard.press('ControlOrMeta+Shift+p');
      const search = p.getByRole('textbox', { name: 'Search commands', exact: true });
      await search.waitFor();
      await search.fill('drawing.selection.other');
      await search.press('Enter');
      await keyboardPicker.waitFor();
      assert.equal(await keyboardPicker.locator('button[data-candidate]').count(), 2);
      await p.keyboard.press('Escape');
      await keyboardPicker.waitFor({ state: 'hidden' });
      assert.equal(await p.locator('svg.drawing').getAttribute('viewBox'), before);
      await objects.last().locator('text.ink').click({ button: 'right' });
      const menu = p.getByRole('dialog', { name: 'Drawing object actions', exact: true });
      const command = menu.getByRole('button', { name: 'Select other…', exact: true });
      await until(async () => await command.isEnabled());
      await command.click();
      const picker = p.getByRole('dialog', { name: 'Select other drawing object', exact: true });
      await picker.waitFor();
      const rows = picker.locator('button[data-candidate]');
      assert.equal(await rows.count(), 2);
      const target = await rows.last().getAttribute('data-candidate');
      await rows.last().focus();
      await until(
        async () =>
          (await p.locator(`svg.drawing [data-object="${target}"].linked-highlight`).count()) === 1,
      );
      const selectedBefore = await p
        .locator('svg.drawing .selected[data-object]')
        .evaluateAll((nodes) => nodes.map((node) => node.dataset.object));
      await p.keyboard.press('Escape');
      await picker.waitFor({ state: 'hidden' });
      assert.deepEqual(
        await p
          .locator('svg.drawing .selected[data-object]')
          .evaluateAll((nodes) => nodes.map((node) => node.dataset.object)),
        selectedBefore,
      );
      assert.equal(await p.locator('svg.drawing').getAttribute('viewBox'), before);
      await p.mouse.move(10, 10);
      await until(async () => (await p.locator('svg.drawing .linked-highlight').count()) === 0);
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(originalProject);
    }
  });
  test('additive picking preserves the group, and group menus delete both drawings in one undoable command', async () => {
    const originalProject = JSON.parse(await readFile(project(), 'utf8'));
    const p = await page();
    try {
      const objects = await overlaps(p, button, until);
      const original = await p
        .locator('svg.drawing .selected[data-object]')
        .getAttribute('data-object');
      await p.locator('.canvas').press('Shift+F10');
      const menu = p.getByRole('dialog', { name: 'Drawing object actions', exact: true });
      const command = menu.getByRole('button', { name: 'Select other…', exact: true });
      await until(async () => await command.isEnabled());
      await command.focus();
      await p.keyboard.press('Enter');
      const picker = p.getByRole('dialog', { name: 'Select other drawing object', exact: true });
      await picker.waitFor();
      const add = picker.getByRole('checkbox', { name: 'Add to selection', exact: true });
      await add.focus();
      await p.keyboard.press('Space');
      assert.equal(await add.isChecked(), true);
      const rows = picker.locator('button[data-candidate]');
      const ids = await rows.evaluateAll((nodes) => nodes.map((node) => node.dataset.candidate));
      const chosen = ids.find((id) => id !== original);
      await picker.locator(`button[data-candidate="${chosen}"]`).focus();
      await p.keyboard.press('Enter');
      await until(
        async () => (await p.locator('svg.drawing .selected[data-object]').count()) === 2,
      );
      const selected = await p
        .locator('svg.drawing .selected[data-object]')
        .evaluateAll((nodes) => nodes.map((node) => node.dataset.object).sort());
      assert.deepEqual(selected, ids.sort());
      await p.locator('.canvas').press('Shift+F10');
      const group = p.getByRole('dialog', { name: 'Drawing selection actions', exact: true });
      await group.waitFor();
      assert.equal(await p.locator('svg.drawing .selected[data-object]').count(), 2);
      await p.keyboard.press('Escape');
      await group.waitFor({ state: 'hidden' });
      assert.equal(await p.locator('svg.drawing .selected[data-object]').count(), 2);
      const requests = [];
      p.on('request', (request) => {
        if (request.url().endsWith('/bridge') && request.method() === 'POST') {
          const body = request.postDataJSON();
          if (body.type === 'action' && body.action === 'selection.properties') requests.push(body);
        }
      });
      await p.locator('.canvas').press('Shift+F10');
      await group.waitFor();
      const properties = group.getByRole('button', { name: 'Properties', exact: true });
      await until(async () => await properties.isEnabled());
      await properties.click();
      await until(async () => requests.length > 0);
      assert.deepEqual(
        requests[0].context.selection.map((target) => `${target.kind}:${target.id}`).sort(),
        selected,
      );
      await until(
        async () => await p.getByRole('button', { name: 'Save project', exact: true }).isEnabled(),
      );
      await p.locator('.canvas').focus();
      await p.keyboard.press('Shift+F10');
      await group.waitFor();
      const remove = group.getByRole('button', { name: 'Delete drawing objects', exact: true });
      await until(async () => await remove.isEnabled());
      await remove.click();
      await until(async () => (await objects.count()) === 0);
      await until(
        async () => await p.getByRole('button', { name: 'Save project', exact: true }).isEnabled(),
      );
      await p.locator('.canvas').focus();
      await p.keyboard.press('ControlOrMeta+z');
      await until(async () => (await objects.count()) === 2);
      await until(
        async () => await p.getByRole('button', { name: 'Save project', exact: true }).isEnabled(),
      );
      assert.deepEqual(
        (await objects.evaluateAll((nodes) => nodes.map((node) => node.dataset.object))).sort(),
        selected,
      );
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(originalProject);
    }
  });
}
