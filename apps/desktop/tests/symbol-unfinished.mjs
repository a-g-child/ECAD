/** Blank authoring, navigable readiness and publication use the real retained Rust draft. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile, writeFile, rm } from 'node:fs/promises';
import { resolve, dirname } from 'node:path';
export function registerSymbolUnfinished({ page, until, project, replaceProject, baseline, root }) {
  test('Blank symbols navigate publication issues and keep unfinished edits undoable until a valid library save', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const file = resolve(dirname(project()), 'symbols.json');
    const old = await readFile(file).catch(() => null);
    await rm(file, { force: true });
    await replaceProject(structuredClone(baseline()));
    const p = await page({ electrical: false });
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
    const model = async () => (await snapshot()).symbol_editor;
    try {
      const before = await snapshot();
      await p.getByRole('tab', { name: 'Library', exact: true }).click();
      await p.getByRole('button', { name: 'Symbol library', exact: true }).click();
      await p
        .getByRole('dialog', { name: 'Symbol library', exact: true })
        .getByRole('button', { name: 'New symbol', exact: true })
        .click();
      await p.getByRole('tabpanel', { name: 'Symbol definition', exact: true }).waitFor();
      assert.deepEqual((await model()).artwork, []);
      assert.deepEqual((await model()).pins, []);
      assert.equal((await model()).issues.length, 2);
      assert.equal(
        await p.locator('.quick-access [data-action="document.save"]').isDisabled(),
        true,
      );
      await p.getByRole('tab', { name: 'Symbol', exact: true }).click();
      await p.locator('details[data-section="symbol-validation"] > summary').click();
      await p.getByRole('button', { name: 'Validate symbol', exact: true }).click();
      await until(
        async () =>
          await p.evaluate(
            () => document.activeElement?.getAttribute('data-symbol-issue') === 'artwork',
          ),
      );

      const issues = p.getByRole('region', { name: 'Symbol validation', exact: true });
      await issues
        .getByRole('button', { name: 'Add at least one connection pin', exact: true })
        .click();
      await p.locator('#symbol-editor-panel[data-tool="pin"]').waitFor();
      const svg = p.locator('#symbol-editor-panel svg.symbol-preview');
      const click = async (x, y) => {
        const q = await svg.evaluate(
          (s, [x, y]) => {
            const q = new DOMPoint(x, y).matrixTransform(s.getScreenCTM());
            return { x: q.x, y: q.y };
          },
          [x, y],
        );
        await p.mouse.click(q.x, q.y);
      };
      await click(-5, 0);
      await until(async () => (await model()).pins.length === 1);
      await p.keyboard.press('Escape');
      await until(async () => (await p.locator('#symbol-editor-panel[data-tool]').count()) === 0);
      await issues
        .getByRole('button', { name: 'Draw at least one artwork object', exact: true })
        .click();
      await p.getByRole('button', { name: 'Draw symbol ellipse', exact: true }).click();
      await p.locator('#symbol-editor-panel[data-tool="ellipse"]').waitFor();
      await click(0, 0);
      await click(10, 6);
      await until(async () => (await model()).issues.length === 0);
      await p.getByRole('button', { name: 'Add symbol pin', exact: true }).click();
      await until(async () => (await model()).pins.length === 2);
      await p.getByRole('button', { name: 'Pin 2', exact: true }).click();
      await p.getByRole('textbox', { name: 'Pin label', exact: true }).fill('1');
      await p.getByRole('button', { name: 'Apply symbol properties', exact: true }).click();
      await until(async () => (await model()).issues.length === 2);
      assert.equal(
        await p.locator('.quick-access [data-action="document.save"]').isDisabled(),
        true,
      );
      const second = (await model()).pins.find((p) => p.position[1] !== '0');
      await issues.locator(`[data-issue-pin="${second.id}"]`).click();
      assert.equal(
        await p
          .getByRole('textbox', { name: 'Pin label', exact: true })
          .evaluate((e) => e === document.activeElement),
        true,
      );
      await p.getByRole('textbox', { name: 'Pin label', exact: true }).fill('2');
      await p.getByRole('textbox', { name: 'Pin label', exact: true }).press('ControlOrMeta+Enter');
      await until(async () => (await model()).issues.length === 0);
      await p.getByRole('textbox', { name: 'Pin label', exact: true }).fill('  ');
      await p.getByRole('textbox', { name: 'Pin label', exact: true }).press('ControlOrMeta+Enter');
      await until(async () => (await model()).issues.length === 1);
      await issues.locator(`[data-issue-pin="${second.id}"]`).click();
      assert.match(
        await p
          .getByRole('button', { name: /Pin \(.*unlabelled\)/ })
          .first()
          .textContent(),
        /unlabelled/,
      );
      await p.getByRole('textbox', { name: 'Pin label', exact: true }).fill('2');
      await p.getByRole('textbox', { name: 'Pin label', exact: true }).press('ControlOrMeta+Enter');
      await until(async () => (await model()).issues.length === 0);
      const name = p.getByRole('textbox', { name: 'Symbol name', exact: true });
      await name.fill('');
      await name.press('ControlOrMeta+Enter');
      await until(async () => (await model()).issues[0]?.field === 'name');
      await p.locator('details[data-section="symbol-definition"] > summary').click();
      await issues.getByRole('button', { name: 'Enter a symbol name', exact: true }).click();
      assert.equal(await name.evaluate((e) => e === document.activeElement), true);
      await name.fill('Completed blank symbol');
      await name.press('ControlOrMeta+Enter');
      await until(async () => (await model()).issues.length === 0);
      await p.getByRole('button', { name: 'Ellipse', exact: true }).click();
      await p.getByRole('button', { name: 'Pin 1', exact: true }).click({ modifiers: ['Shift'] });
      await p.getByRole('button', { name: 'Pin 2', exact: true }).click({ modifiers: ['Shift'] });
      const complete = await model();
      await p.getByRole('button', { name: 'Delete symbol selection', exact: true }).click();
      await until(async () => (await model()).artwork.length === 0);
      assert.deepEqual((await model()).pins, []);
      await p.locator('.quick-access [data-action="document.undo"]').click();
      await until(async () => (await model()).issues.length === 0);
      assert.deepEqual((await model()).artwork, complete.artwork);
      assert.deepEqual((await model()).pins, complete.pins);
      await p.screenshot({ path: resolve(root, 'target/ui/symbol-readiness.png') });
      await p.locator('.quick-access [data-action="document.save"]').click();
      await until(async () => (await model()).dirty === false);
      const saved = JSON.parse(await readFile(file, 'utf8'));
      assert.equal(saved.revisions[0].body.name, 'Completed blank symbol');
      assert.equal(saved.revisions[0].body.pins.length, 2);
      assert.deepEqual((await snapshot()).revision, before.revision);
      assert.deepEqual((await snapshot()).scene, before.scene);
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      if (old) await writeFile(file, old);
      else await rm(file, { force: true });
      await replaceProject(original);
    }
  });
}
