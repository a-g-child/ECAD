import { activeSheetId } from './sheet-navigation.mjs';
/** Current-project discovery uses real projection, registry reveal and captured editor activation. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { resolve } from 'node:path';
import { menuCommand } from './command-surface.mjs';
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
const dialog = (p) => p.getByRole('dialog', { name: 'Search commands', exact: true });
async function open(p, objects = true) {
  await p.locator('.canvas').focus();
  await p.keyboard.press('ControlOrMeta+Shift+p');
  await dialog(p).waitFor();
  if (objects) await dialog(p).getByRole('radio', { name: 'Design objects', exact: true }).check();
  return dialog(p).getByRole('textbox', {
    name: objects ? 'Search design objects' : 'Search commands',
    exact: true,
  });
}
async function unchanged(p, before) {
  const after = await observe(p);
  for (const key of ['revision', 'dirty', 'scene']) assert.deepEqual(after[key], before[key]);
}
export function registerDesignSearch({ page, until, project, replaceProject, baseline, root }) {
  const duplicate = '9'.repeat(32),
    second = '2'.repeat(32);
  async function fixture() {
    const data = structuredClone(baseline());
    data.devices.push({
      ...data.devices.find((d) => d.designation === '-Sensor'),
      id: duplicate,
      subsystem: null,
      terminals: [],
    });
    data.devices.push({
      ...data.devices[0],
      id: '00000000000000000000000000000007',
      designation: '-ID-collision',
      subsystem: null,
      terminals: [],
    });
    data.sheets.push({
      ...data.sheets[0],
      id: second,
      number: 'S2',
      title: 'Sensor detail Ω',
      placement: null,
    });
    data.drawing_documents[0].sheets.push(second);
    await replaceProject(data);
  }
  test('design search groups exact wire numbers and duplicate physical names without editing or moving the canvas', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    await fixture();
    const p = await page();
    try {
      await p
        .locator('.tree-item[data-object="conductor:00000000000000000000000000000001"]')
        .click();
      const number = p.getByRole('textbox', { name: 'Wire number', exact: true });
      await number.fill('0007');
      await number.press('Enter');
      await until(async () =>
        (await observe(p)).design_search.some((r) => r.label === 'Wire 0007'),
      );
      const before = await observe(p),
        camera = await p.locator('svg.drawing').getAttribute('viewBox');
      const selected = await p
        .locator('.tree-item.selected')
        .evaluateAll((nodes) => nodes.map((n) => n.dataset.object));
      const input = await open(p);
      const palette = dialog(p);
      for (const name of ['Devices', 'Wires and conductors', 'Cables', 'Sheets'])
        assert.equal(
          await palette
            .locator('section')
            .filter({ has: p.getByRole('heading', { name, exact: true }) })
            .count(),
          1,
        );
      await input.fill('-Sensor');
      const duplicates = palette.locator('[data-design-result^="device:"]');
      assert.equal(await duplicates.count(), 2);
      assert.notEqual(
        await duplicates.first().getAttribute('title'),
        await duplicates.last().getAttribute('title'),
      );
      assert.match(await duplicates.first().getAttribute('aria-label'), /ID /);
      await input.fill(' ＷＩＲＥ ０００７ ');
      assert.equal(await palette.locator('[data-design-result]').count(), 1);
      assert.equal(
        await palette.locator('[data-design-result]').getAttribute('data-design-result'),
        'conductor:00000000000000000000000000000001',
      );
      await input.fill('0007');
      assert.equal(
        await palette.locator('[data-design-result]').first().getAttribute('data-design-result'),
        'conductor:00000000000000000000000000000001',
      );
      await p.setViewportSize({ width: 960, height: 640 });
      assert.equal(await palette.evaluate((n) => n.scrollWidth > n.clientWidth), false);
      await p.screenshot({ path: resolve(root, 'target/ui/design-search.png') });
      await input.press('Escape');
      await palette.waitFor({ state: 'hidden' });
      await p.setViewportSize({ width: 1360, height: 880 });
      await unchanged(p, before);
      assert.equal(await p.locator('svg.drawing').getAttribute('viewBox'), camera);
      assert.deepEqual(
        await p
          .locator('.tree-item.selected')
          .evaluateAll((nodes) => nodes.map((n) => n.dataset.object)),
        selected,
      );
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
  test('design search reveals the exact unplaced duplicate and opens the captured sheet through shared navigation', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    await fixture();
    const p = await page();
    try {
      const before = await observe(p),
        camera = await p.locator('svg.drawing').getAttribute('viewBox');
      const requests = [];
      p.on('request', (r) => {
        if (r.url().endsWith('/bridge') && r.method() === 'POST') requests.push(r.postDataJSON());
      });
      const input = await open(p);
      await input.fill('-Sensor');
      await dialog(p).locator(`[data-design-result="device:${duplicate}"]`).click();
      const revealed = p.locator(`.tree-item[data-object="device:${duplicate}"]`);
      await until(async () => await revealed.evaluate((n) => n === document.activeElement));
      assert.equal(await p.locator('svg.drawing').getAttribute('viewBox'), camera);
      const find = requests.find(
        (r) => r.type === 'action' && r.action === 'selection.find_in_explorer',
      );
      assert.equal(find.context.selection[0].id, duplicate);
      assert.deepEqual(find.context.revision, before.revision);
      await unchanged(p, before);
      const sheet = await open(p);
      await sheet.fill('S2 Ω');
      await dialog(p).locator(`[data-design-result="sheet:${second}"]`).click();
      await until(async () => (await activeSheetId(p)) === second);
      assert.equal(await p.locator('.editor-tab.active').getAttribute('data-kind'), 'sheet');
      const activation = requests.find(
        (r) => r.type === 'activate_editor' && r.target.sheet === second,
      );
      assert.deepEqual(activation.context.revision, before.revision);
      assert.equal(activation.target.project, before.project_handle);
      await unchanged(p, before);
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
  test('recent commands and native search modes protect composition and preserve pending property input', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    await fixture();
    const p = await page();
    try {
      const before = await observe(p);
      let input = await open(p, false);
      await input.fill('drawing.view.fit');
      const fitted = p.waitForResponse(
        (r) =>
          r.url().endsWith('/bridge') && r.request().postDataJSON()?.action === 'drawing.view.fit',
      );
      await input.press('Enter');
      await fitted;
      await until(
        async () => await p.getByRole('button', { name: 'Save project', exact: true }).isEnabled(),
      );
      input = await open(p, false);
      assert.equal(
        await dialog(p)
          .locator('.palette-results [data-command]')
          .first()
          .getAttribute('data-command'),
        'drawing.view.fit',
      );
      await dialog(p)
        .getByRole('heading', { name: 'Recently chosen · this session', exact: true })
        .waitFor();
      const commands = dialog(p).getByRole('radio', { name: 'Commands', exact: true });
      await commands.focus();
      await p.keyboard.press('ArrowRight');
      assert.equal(
        await dialog(p).getByRole('radio', { name: 'Design objects', exact: true }).isChecked(),
        true,
      );
      input = dialog(p).getByRole('textbox', { name: 'Search design objects', exact: true });
      await input.fill('-Sensor');
      await input.dispatchEvent('compositionstart');
      await input.press('Enter');
      assert.equal(await dialog(p).isVisible(), true);
      await input.press('Escape');
      assert.equal(await dialog(p).isVisible(), true);
      await input.dispatchEvent('compositionend');
      await input.press('Escape');
      await p.locator('.tree-item[data-object="label:00000000000000000000000000000001"]').click();
      const text = p.locator('[data-property="drawing_text"] textarea');
      await text.fill('Pending search draft');
      await until(async () => !!(await observe(p)).inspector_pending);
      const pending = await observe(p);
      await menuCommand(p, 'View', 'workspace.palette');
      await dialog(p).getByRole('radio', { name: 'Design objects', exact: true }).check();
      await dialog(p)
        .getByRole('textbox', { name: 'Search design objects', exact: true })
        .fill('-Sensor');
      const rows = dialog(p).locator('[data-design-result^="device:"]');
      assert.equal(await rows.count(), 2);
      assert.equal(await rows.first().isDisabled(), true);
      assert.match(await rows.first().getAttribute('aria-description'), /pending input/);
      await p.keyboard.press('Escape');
      assert.equal(await text.inputValue(), 'Pending search draft');
      for (const key of ['revision', 'scene', 'dirty', 'inspector_pending'])
        assert.deepEqual((await observe(p))[key], pending[key]);
      await text.press('Escape');
      await until(async () => !(await observe(p)).inspector_pending);
      await unchanged(p, before);
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
}
