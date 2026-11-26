import { activeSheetId } from './sheet-navigation.mjs';
/** Real Rust tracing navigates repeated sheet appearances and retains its seed after edits. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { menuCommand } from './command-surface.mjs';
export function registerPhysicalTrace({ page, until, project, replaceProject, baseline }) {
  const id = (n) => n.toString(16).padStart(32, '0');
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
  test('physical trace links every sheet appearance and refreshes the original seed after another object is selected', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const data = structuredClone(baseline());
    data.sheets.push({
      ...structuredClone(data.sheets[0]),
      id: id(2),
      number: 'S2',
      title: 'Trace duplicate',
    });
    data.drawing_documents[0].sheets.push(id(2));
    await replaceProject(data);
    const p = await page();
    try {
      const wire = p.locator(`.tree-item[data-object="conductor:${id(1)}"]`);
      await wire.click();
      const before = await observe(p);
      await menuCommand(p, 'Reports', 'reports.trace');
      const panel = p.locator('.report-pane');
      await panel.getByText('Physical connection trace', { exact: true }).waitFor();
      await until(async () => (await panel.locator('[data-trace-member]').count()) === 5);
      const member = panel.locator(`[data-trace-member="conductor:${id(1)}"]`);
      assert.equal(await member.getByRole('button', { name: /^Locate on / }).count(), 2);
      await member
        .getByRole('button', { name: 'Locate on S2 · Trace duplicate', exact: true })
        .click();
      await until(async () => (await activeSheetId(p)) === id(2));
      assert.equal(
        await p.locator('.tree-item.selected').getAttribute('data-object'),
        `route:${id(1)}`,
      );
      assert.deepEqual((await observe(p)).revision, before.revision);
      await panel
        .locator(`[data-trace-member="terminal:${data.conductors.find((c) => c.id === id(1)).a}"]`)
        .getByRole('button', { name: 'Inspect electrical object', exact: true })
        .click();
      await until(
        async () =>
          (await p.locator('.tree-item.selected').getAttribute('data-object')) ===
          `terminal:${data.conductors.find((c) => c.id === id(1)).a}`,
      );
      await wire.click();
      const number = p.getByRole('textbox', { name: 'Wire number', exact: true });
      await number.fill('00042');
      await number.press('Enter');
      await panel
        .getByText('The document changed. Refresh this trace to show current connections.', {
          exact: true,
        })
        .waitFor();
      await p.locator(`.tree-item[data-object="device:${id(3)}"]`).click();
      const requests = [];
      p.on('request', (r) => {
        if (r.url().endsWith('/bridge') && r.method() === 'POST') requests.push(r.postDataJSON());
      });
      await panel.getByRole('button', { name: 'Refresh trace', exact: true }).click();
      await panel.getByText('Wire 00042', { exact: true }).waitFor();
      const refresh = requests.find((r) => r.type === 'action' && r.action === 'reports.trace');
      assert.deepEqual(refresh.context.selection, [{ kind: 'conductor', id: id(1) }]);
      assert.deepEqual((await observe(p)).revision, refresh.context.revision);
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
  test('pending wire properties disable trace navigation without completing the draft', async () => {
    const p = await page();
    try {
      await p.locator(`.tree-item[data-object="conductor:${id(1)}"]`).click();
      await menuCommand(p, 'Reports', 'reports.trace');
      const panel = p.locator('.report-pane');
      await panel.locator('[data-trace-member]').first().waitFor();
      const before = await observe(p);
      const number = p.getByRole('textbox', { name: 'Wire number', exact: true });
      await number.fill('UNFINISHED');
      assert.equal(
        await panel.getByRole('button', { name: 'Refresh trace', exact: true }).isDisabled(),
        true,
      );
      assert.equal(
        await panel
          .getByRole('button', { name: 'Inspect electrical object', exact: true })
          .first()
          .isDisabled(),
        true,
      );
      assert.deepEqual((await observe(p)).revision, before.revision);
      assert.equal(await number.inputValue(), 'UNFINISHED');
      await number.press('Escape');
      await until(
        async () =>
          !(await panel.getByRole('button', { name: 'Refresh trace', exact: true }).isDisabled()),
      );
      assert.deepEqual((await observe(p)).revision, before.revision);
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
    }
  });
}
