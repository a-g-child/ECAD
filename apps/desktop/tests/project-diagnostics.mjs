import { automaticForm } from './automatic-form.mjs';
/** Structured draft diagnostics keep physical identity, membership and revision-captured actions. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
export function registerProjectDiagnostics({ page, until, project, replaceProject, baseline }) {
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
  test('Cable and spare diagnostics open exact captured reviews and reject a delayed stale endpoint action', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const seeded = structuredClone(baseline());
    const source = seeded.cables[0];
    const spare = '00000000000000000000000000d16001';
    const group = '00000000000000000000000000d16002';
    const empty = '00000000000000000000000000d16003';
    const partial = '00000000000000000000000000d16004';
    seeded.conductors.push(
      { id: spare, a: null, b: null },
      { id: partial, a: seeded.conductors.find((c) => c.id === source.conductors[0]).a, b: null },
    );
    seeded.cables.push(
      { ...structuredClone(source), id: group, designation: '-DIAG-Spare', conductors: [spare] },
      { ...structuredClone(source), id: empty, designation: '-DIAG-Empty', conductors: [] },
    );
    for (const key of ['conductors', 'cables'])
      seeded[key].sort((a, b) => a.id.localeCompare(b.id));
    await replaceProject(seeded);
    const p = await page({ electrical: false });
    let release;
    try {
      const before = await snapshot(p);
      const menu = p
        .locator('.menubar .menu')
        .filter({ has: p.locator('summary', { hasText: /^Reports$/ }) });
      await menu.locator('summary').click();
      await menu.getByRole('button', { name: 'Project diagnostics', exact: true }).click();
      const panel = p.locator('.report-pane');
      const spareRow = panel.locator(`[data-diagnostic="conductor:${spare}"]`);
      const emptyRow = panel.locator(`[data-diagnostic="cable:${empty}"]`);
      await spareRow.waitFor();
      assert.equal(await spareRow.count(), 1);
      assert.equal(await spareRow.getAttribute('data-diagnostic-kind'), 'unterminated_conductor');
      assert.ok((await spareRow.innerText()).includes('-DIAG-Spare'));
      assert.equal(await emptyRow.getAttribute('data-diagnostic-kind'), 'empty_cable');
      assert.ok((await emptyRow.innerText()).includes('-DIAG-Empty'));
      assert.deepEqual((await snapshot(p)).revision, before.revision);
      await spareRow.getByRole('button', { name: 'Review wire endpoints', exact: true }).click();
      const endpoints = p.getByRole('dialog', { name: 'Review wire endpoints', exact: true });
      await endpoints.waitFor();
      await endpoints.getByText(`Conductor ${spare}`, { exact: false }).waitFor();
      assert.equal(
        await spareRow
          .getByRole('button', { name: 'Review wire endpoints', exact: true })
          .isDisabled(),
        true,
      );
      await endpoints.getByRole('button', { name: 'Cancel', exact: true }).click();
      await endpoints.waitFor({ state: 'hidden' });
      const partialRow = panel.locator(`[data-diagnostic="conductor:${partial}"]`);
      assert.equal(await partialRow.getAttribute('data-diagnostic-kind'), 'free_conductor_end');
      assert.equal(
        await partialRow.getByRole('button', { name: 'Review cable', exact: true }).count(),
        0,
      );
      await partialRow.getByRole('button', { name: 'Review wire endpoints', exact: true }).click();
      await endpoints.waitFor();
      assert.equal(
        await endpoints.getByRole('combobox', { name: 'Conductor end', exact: true }).inputValue(),
        'B',
      );
      await endpoints.getByRole('button', { name: 'Cancel', exact: true }).click();
      await endpoints.waitFor({ state: 'hidden' });
      await spareRow.getByRole('button', { name: 'Review cable', exact: true }).click();
      const cables = p.getByRole('dialog', { name: 'Cables and cores', exact: true });
      await cables.waitFor();
      assert.equal(
        await cables.getByRole('combobox', { name: 'Cable', exact: true }).inputValue(),
        group,
      );
      assert.equal(
        await cables
          .getByRole('checkbox', { name: `Include core ${spare}`, exact: true })
          .isChecked(),
        true,
      );
      await cables.getByRole('button', { name: 'Cancel', exact: true }).click();
      await cables.waitFor({ state: 'hidden' });
      await emptyRow.getByRole('button', { name: 'Review cable', exact: true }).click();
      await cables.waitFor();
      assert.equal(
        await cables.getByRole('combobox', { name: 'Cable', exact: true }).inputValue(),
        empty,
      );
      await cables
        .getByRole('textbox', { name: 'Cable designation', exact: true })
        .fill('-DIAG-Renamed');
      await automaticForm(cables);
      await until(
        async () =>
          !(await cables
            .getByRole('button', { name: 'Apply cable changes', exact: true })
            .isDisabled()),
      );
      await cables.getByRole('button', { name: 'Apply cable changes', exact: true }).click();
      await cables.waitFor({ state: 'hidden' });
      await panel.getByText('The document changed.', { exact: false }).waitFor();
      assert.equal(await panel.locator('tr').count(), 0);
      await panel.getByRole('button', { name: 'Refresh diagnostics', exact: true }).click();
      await until(async () => (await emptyRow.innerText()).includes('-DIAG-Renamed'));
      await p.locator('.quick-access [data-action="document.undo"]').click();
      await panel.getByText('The document changed.', { exact: false }).waitFor();
      await panel.getByRole('button', { name: 'Refresh diagnostics', exact: true }).click();
      await until(async () => (await emptyRow.innerText()).includes('-DIAG-Empty'));
      // Hold the successful captured inspect reply while another valid bridge action changes the revision.
      let held = false;
      const gate = new Promise((resolve) => {
        release = resolve;
      });
      await p.route('**/bridge', async (route) => {
        const request = route.request().postDataJSON();
        if (request?.type === 'inspect' && request.context?.selection?.[0]?.id === spare && !held) {
          const response = await route.fetch();
          held = true;
          await gate;
          await route.fulfill({ response });
        } else await route.continue();
      });
      await spareRow.getByRole('button', { name: 'Review wire endpoints', exact: true }).click();
      await until(() => held);
      const changed = await p.evaluate(async () => {
        const request = async (body) =>
          await (
            await fetch('/bridge', {
              method: 'POST',
              headers: { 'Content-Type': 'application/json' },
              body: JSON.stringify(body),
            })
          ).json();
        const state = (await request({ type: 'snapshot' })).ok.snapshot;
        return request({
          type: 'action',
          action: 'document.redo',
          input: state.next_input,
          context: {
            revision: state.revision,
            selection: [],
            view: null,
            sheet: null,
            focus: 'workspace',
          },
        });
      });
      assert.ok(changed.ok);
      release();
      release = null;
      await panel.getByText('The document changed.', { exact: false }).waitFor();
      assert.equal(await endpoints.isVisible(), false);
      assert.equal(await cables.isVisible(), false);
      assert.equal(await panel.locator('tr').count(), 0);
      await p.unroute('**/bridge');
      await panel.getByRole('button', { name: 'Refresh diagnostics', exact: true }).click();
      await until(async () => (await emptyRow.innerText()).includes('-DIAG-Renamed'));
      assert.deepEqual(p.errors, []);
    } finally {
      release?.();
      await p.close();
      await replaceProject(original);
    }
  });
}
