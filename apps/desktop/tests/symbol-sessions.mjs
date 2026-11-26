import { openSymbolEditor } from './symbol-fixture.mjs';
import { seedSymbol } from './symbol-fixture.mjs';
/** Retained drafts, per-tab presentation, owner-aware closing and shared local pin tools. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile, writeFile, rm } from 'node:fs/promises';
import { dirname, resolve } from 'node:path';
export function registerSymbolSessions({ page, until, project, replaceProject, baseline, root }) {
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
  test('Symbol sessions retain independent history selection cameras and save the correct owner when closing an inactive tab', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const file = resolve(dirname(project()), 'symbols.json'),
      old = await readFile(file).catch(() => null);
    await rm(file, { force: true });
    await replaceProject(structuredClone(baseline()));
    const p = await page({ electrical: false });
    let pinAdds = 0;
    await p.route('**/bridge', async (route) => {
      const request = route.request().postDataJSON();
      if (request?.type === 'action' && request.action === 'symbol.pin.add' && ++pinAdds === 2) {
        const response = await route.fetch();
        await new Promise((resolve) => setTimeout(resolve, 150));
        await route.fulfill({ response });
      } else await route.continue();
    });
    try {
      const before = await snapshot(p);
      await p.getByRole('tab', { name: 'Library', exact: true }).click();
      await p.getByRole('button', { name: 'Symbol library', exact: true }).click();
      await p
        .getByRole('dialog', { name: 'Symbol library', exact: true })
        .getByRole('button', { name: 'New symbol', exact: true })
        .click();
      await p.getByRole('tabpanel', { name: 'Symbol definition', exact: true }).waitFor();
      await seedSymbol(p, until, () => snapshot(p));
      const name = () => p.getByRole('textbox', { name: 'Symbol name', exact: true });
      const rename = async (value) => {
        await name().fill(value);
        await name().press('ControlOrMeta+Enter');
        await until(async () => (await snapshot(p)).symbol_editor.name === value);
        await until(async () => await name().evaluate((e) => !e.closest('[inert]')));
      };
      await rename('Session Alpha');
      const alpha = (await snapshot(p)).symbol_tab.session;
      assert.equal(
        await p.locator('.quick-access [data-action="document.save"]').getAttribute('aria-label'),
        'Save symbol revision to library',
      );
      await p.getByRole('button', { name: 'Path 1', exact: true }).click();
      await p.getByRole('tab', { name: 'Symbol', exact: true }).click();
      await p.getByRole('button', { name: 'Fit symbol definition', exact: true }).click();
      await until(
        async () =>
          (await p.locator('#symbol-editor-panel svg.symbol-preview').getAttribute('viewBox')) !==
          '-20 -20 80 60',
      );
      const camera = await p
        .locator('#symbol-editor-panel svg.symbol-preview')
        .getAttribute('viewBox');
      await p.getByRole('button', { name: 'New symbol definition', exact: true }).click();
      await until(async () => (await snapshot(p)).symbol_tabs.length === 2);
      await seedSymbol(p, until, () => snapshot(p));
      await rename('Session Beta');
      const beta = (await snapshot(p)).symbol_tab.session;
      assert.equal(
        await p.locator('.quick-access [data-action="document.save"]').getAttribute('aria-label'),
        'Save symbol revision to project',
      );
      await p.getByRole('button', { name: 'Pin 1', exact: true }).click();
      const undo = () => p.locator('.quick-access [data-action="document.undo"]').click();
      await undo();
      await until(async () => (await snapshot(p)).symbol_editor.name !== 'Session Beta');
      await p.locator('.quick-access [data-action="document.redo"]').click();
      await until(async () => (await snapshot(p)).symbol_editor.name === 'Session Beta');
      const tabs = p.getByRole('tablist', { name: 'Open visual editors' });
      const activate = async (session) => {
        await tabs.locator(`[role="tab"][data-editor-key="symbol:${session}"]`).click();
        await until(async () => (await snapshot(p)).symbol_tab.session === session);
      };
      // Invalid raw fields cannot disappear into a different retained session.
      const invalid = p.getByRole('textbox', { name: 'Pin lead length (µm)', exact: true });
      await invalid.fill('invalid length');
      await tabs.locator(`[role="tab"][data-editor-key="symbol:${alpha}"]`).click();
      await until(
        async () =>
          !(await p.getByRole('button', { name: 'Revert fields', exact: true }).isDisabled()),
      );
      assert.equal((await snapshot(p)).symbol_tab.session, beta);
      assert.equal(await invalid.inputValue(), 'invalid length');
      await p.getByRole('button', { name: 'Revert fields', exact: true }).click();
      await until(
        async () =>
          !(await p
            .getByRole('button', { name: 'Duplicate symbol selection', exact: true })
            .isDisabled()),
      );
      await until(async () => (await p.locator('.status-message.error').count()) === 0);
      await activate(alpha);
      assert.equal(
        await p.locator('#symbol-editor-panel svg.symbol-preview').getAttribute('viewBox'),
        camera,
      );
      assert.equal(
        await p.getByRole('spinbutton', { name: 'Rectangle width (µm)', exact: true }).count(),
        1,
      );
      await activate(beta);
      assert.equal(
        await p.locator('#symbol-editor-panel svg.symbol-preview').getAttribute('viewBox'),
        '-20 -20 80 60',
      );
      assert.equal(
        await p.getByRole('textbox', { name: 'Pin label', exact: true }).inputValue(),
        '1',
      );
      assert.equal(await p.locator('[data-symbol-origin]').count(), 1);
      await p.screenshot({ path: resolve(root, 'target/ui/symbol-sessions.png') });
      const closeAlpha = () =>
        p.getByRole('button', { name: 'Close Symbol: Session Alpha', exact: true }).click();
      await closeAlpha();
      const choice = p.getByRole('dialog', { name: 'Close symbol draft', exact: true });
      await choice.getByRole('button', { name: 'Cancel', exact: true }).click();
      await until(async () => (await snapshot(p)).symbol_tab.session === beta);
      await closeAlpha();
      await choice.getByRole('button', { name: 'Save revision', exact: true }).click();
      await until(
        async () =>
          (await snapshot(p)).symbol_tabs.length === 1 &&
          (await snapshot(p)).symbol_tab.session === beta,
      );
      const library = JSON.parse(await readFile(file, 'utf8'));
      assert.equal(library.revisions.length, 1);
      assert.equal(library.revisions[0].body.name, 'Session Alpha');
      const after = await snapshot(p);
      assert.deepEqual(after.revision, before.revision);
      assert.deepEqual(after.scene, before.scene);
      assert.equal(after.symbol_editor.name, 'Session Beta');
      await p.getByRole('button', { name: 'Close Symbol: Session Beta', exact: true }).click();
      await choice.getByRole('button', { name: 'Discard draft', exact: true }).click();
      await until(async () => (await snapshot(p)).symbol_tabs.length === 0);
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      if (old) await writeFile(file, old);
      else await rm(file, { force: true });
      await replaceProject(original);
    }
  });
  test('Local pin tools repeat grid-snapped final clicks and duplicate delete with independent exact history', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    await replaceProject(structuredClone(baseline()));
    const p = await page({ electrical: false });
    const trace = [];
    p.on('request', (r) => {
      if (r.url().endsWith('/bridge')) {
        const q = r.postDataJSON();
        if (q?.type !== 'snapshot') trace.push(q);
      }
    });
    try {
      const before = await snapshot(p);
      await p.getByRole('tab', { name: 'Library', exact: true }).click();
      await openSymbolEditor(p);
      await p.getByRole('tab', { name: 'Symbol', exact: true }).click();
      const svg = p.locator('#symbol-editor-panel svg.symbol-preview');
      const screen = (x, y) =>
        svg.evaluate(
          (s, [x, y]) => {
            const q = new DOMPoint(x, y).matrixTransform(s.getScreenCTM());
            return { x: q.x, y: q.y };
          },
          [x, y],
        );
      await p.locator('.statusbar [data-action="drawing.grid.toggle"]').click({ button: 'right' });
      const settings = p.getByRole('dialog', { name: 'Drawing grid settings', exact: true });
      await settings.getByRole('textbox', { name: /Grid spacing/ }).fill('1 mm');
      await settings.getByRole('checkbox', { name: 'Snap to grid', exact: true }).check();
      await settings.getByRole('button', { name: 'Apply grid settings', exact: true }).click();
      let delayed = false;
      await p.route('**/bridge', async (route) => {
        if (route.request().postDataJSON()?.type === 'symbol_preview' && !delayed) {
          delayed = true;
          await new Promise((r) => setTimeout(r, 150));
        }
        await route.continue();
      });
      await p.getByRole('button', { name: 'Place symbol pin', exact: true }).click();
      await p.locator('#symbol-editor-panel[data-tool="pin"]').waitFor();
      const hover = await screen(1.1, 12.1),
        final = await screen(2.1, 15.1);
      await p.mouse.move(hover.x, hover.y);
      await p.mouse.click(final.x, final.y);
      await until(async () => (await snapshot(p)).symbol_editor.pins.length === 3);
      await p.locator('#symbol-editor-panel[data-tool="pin"]').waitFor();
      let model = (await snapshot(p)).symbol_editor;
      const third = model.pins.find((pin) => pin.label === '3');
      assert.deepEqual(third.position, ['2000', '15000']);
      const next = await screen(4.1, 16.1);
      await p.mouse.click(next.x, next.y);
      await until(async () => (await snapshot(p)).symbol_editor.pins.length === 4);
      await p.locator('#symbol-editor-panel[data-tool="pin"]').waitFor();
      await p.keyboard.press('Escape');
      await until(async () => (await p.locator('#symbol-editor-panel[data-tool]').count()) === 0);
      await p.unroute('**/bridge');
      model = (await snapshot(p)).symbol_editor;
      const fourth = model.pins.find((pin) => pin.label === '4');
      assert.deepEqual(fourth.position, ['4000', '16000']);
      assert.equal(delayed, true);
      const undo = () => p.locator('.quick-access [data-action="document.undo"]').click(),
        redo = () => p.locator('.quick-access [data-action="document.redo"]').click();
      await undo();
      await until(async () => (await snapshot(p)).symbol_editor.pins.length === 3);
      await redo();
      await until(async () => (await snapshot(p)).symbol_editor.pins.length === 4);
      assert.deepEqual(
        (await snapshot(p)).symbol_editor.pins.find((pin) => pin.label === '4'),
        fourth,
      );
      await p.getByRole('button', { name: 'Duplicate symbol selection', exact: true }).click();
      await until(async () => (await snapshot(p)).symbol_editor.pins.length === 5);
      assert.deepEqual(
        (await snapshot(p)).symbol_editor.pins.find((pin) => pin.label === '4'),
        fourth,
      );
      await undo();
      await until(async () => (await snapshot(p)).symbol_editor.pins.length === 4);
      await p.getByRole('button', { name: 'Path 1', exact: true }).click();
      const paths = (await snapshot(p)).symbol_editor.strokes;
      await p.getByRole('button', { name: 'Duplicate symbol selection', exact: true }).click();
      await until(
        async () => (await snapshot(p)).symbol_editor.strokes.length === paths.length + 1,
      );
      assert.equal(
        await p.locator('#symbol-editor-panel').evaluate((node) => node === document.activeElement),
        true,
      );
      await p.keyboard.press('Delete');
      await until(async () => (await snapshot(p)).symbol_editor.strokes.length === paths.length);
      await undo();
      await until(
        async () => (await snapshot(p)).symbol_editor.strokes.length === paths.length + 1,
      );
      assert.deepEqual((await snapshot(p)).revision, before.revision);
      assert.deepEqual((await snapshot(p)).scene, before.scene);
      assert.deepEqual(p.errors, []);
    } catch (error) {
      const state = await snapshot(p);
      error.message +=
        '\n' +
        JSON.stringify({
          status: await p.locator('.status-message').textContent(),
          model: state.symbol_editor,
          trace: trace.slice(-14),
        });
      throw error;
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
}
