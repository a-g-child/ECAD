import { automaticForm } from './automatic-form.mjs';
/** Real cable ownership edits preserve conductors, drawings and exact project history. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
export function registerCableReview({ page, until, project, replaceProject, baseline }) {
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
  test('Cable review requires explicit transfers, retains empty sources and preserves all wiring through undo and reopen', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    await replaceProject(structuredClone(baseline()));
    const p = await page({ electrical: false });
    try {
      const stored = JSON.parse(await readFile(project(), 'utf8'));
      const source = stored.cables.find((c) => c.conductors.length);
      const core = source.conductors[0];
      const before = await snapshot(p);
      const dialog = p.getByRole('dialog', { name: 'Cables and cores', exact: true });
      const open = async () => {
        const menu = p
          .locator('.menubar .menu')
          .filter({ has: p.locator('summary', { hasText: /^Edit$/ }) });
        await menu.locator('summary').click();
        await menu.getByRole('button', { name: 'Cables and cores…', exact: true }).click();
        await dialog.waitFor();
      };
      const save = async () => {
        await p.locator('.quick-access [data-action="document.save"]').click();
        await until(async () => !(await snapshot(p)).dirty);
      };
      const fill = async () => {
        await dialog
          .getByRole('textbox', { name: 'Cable designation', exact: true })
          .fill('-UI-Cable\nα');
        await dialog
          .getByRole('combobox', { name: 'Cable end A', exact: true })
          .selectOption(`${source.a.kind}:${source.a.id}`);
        await dialog
          .getByRole('combobox', { name: 'Cable end B', exact: true })
          .selectOption(`${source.b.kind}:${source.b.id}`);
        await dialog.getByRole('checkbox', { name: `Include core ${core}`, exact: true }).check();
      };
      const preview = () => automaticForm(dialog);
      const ready = () =>
        until(
          async () =>
            !(await dialog
              .getByRole('button', { name: 'Apply cable changes', exact: true })
              .isDisabled()),
        );
      await open();
      const cancelledId = await dialog
        .getByRole('combobox', { name: 'Cable', exact: true })
        .inputValue();
      await fill();
      assert.equal(
        await dialog.getByRole('combobox', { name: 'Cable', exact: true }).isDisabled(),
        true,
      );
      await preview();
      await until(async () =>
        (await dialog.getByRole('alert').innerText()).includes('Approve exactly'),
      );
      assert.equal(
        await dialog.getByRole('button', { name: 'Apply cable changes', exact: true }).isDisabled(),
        true,
      );
      await dialog.getByRole('checkbox', { name: `Approve transfer ${core}`, exact: true }).check();
      await preview();
      await ready();
      await dialog.getByRole('button', { name: 'Cancel', exact: true }).click();
      await dialog.waitFor({ state: 'hidden' });
      assert.deepEqual((await snapshot(p)).objects, before.objects);
      assert.deepEqual((await snapshot(p)).revision, before.revision);
      await open();
      const id = await dialog.getByRole('combobox', { name: 'Cable', exact: true }).inputValue();
      assert.notEqual(id, cancelledId);
      await fill();
      await dialog.getByRole('checkbox', { name: `Approve transfer ${core}`, exact: true }).check();
      await preview();
      await ready();
      await dialog.getByRole('button', { name: 'Apply cable changes', exact: true }).click();
      await dialog.waitFor({ state: 'hidden' });
      const after = await snapshot(p);
      assert.deepEqual(after.scene, before.scene);
      await save();
      const assigned = JSON.parse(await readFile(project(), 'utf8'));
      const created = assigned.cables.find((c) => c.id === id);
      assert.equal(created.designation, '-UI-Cable\nα');
      assert.deepEqual(created.conductors, [core]);
      assert.deepEqual(
        assigned.cables.find((c) => c.id === source.id).conductors,
        source.conductors.filter((id) => id !== core),
      );
      assert.deepEqual(assigned.conductors, stored.conductors);
      assert.deepEqual(assigned.drawing, stored.drawing);
      assert.equal(assigned.schema_version, stored.schema_version);
      await p.locator('.quick-access [data-action="document.undo"]').click();
      await until(
        async () => JSON.stringify((await snapshot(p)).objects) === JSON.stringify(before.objects),
      );
      await p.locator('.quick-access [data-action="document.redo"]').click();
      await until(
        async () => JSON.stringify((await snapshot(p)).objects) === JSON.stringify(after.objects),
      );
      await p.reload();
      await p.locator('.status-message').filter({ hasText: 'Ready' }).waitFor();
      assert.deepEqual((await snapshot(p)).objects, after.objects);
      await open();
      await dialog.getByRole('combobox', { name: 'Cable', exact: true }).selectOption(id);
      await dialog.getByRole('checkbox', { name: 'Remove cable grouping', exact: true }).check();
      await preview();
      await ready();
      await dialog.getByRole('button', { name: 'Apply cable changes', exact: true }).click();
      await dialog.waitFor({ state: 'hidden' });
      await save();
      const removed = JSON.parse(await readFile(project(), 'utf8'));
      assert.ok(!removed.cables.some((c) => c.id === id));
      assert.deepEqual(removed.conductors, stored.conductors);
      assert.deepEqual(removed.drawing, stored.drawing);
      await p.locator('.quick-access [data-action="document.undo"]').click();
      await until(async () => (await snapshot(p)).dirty);
      await save();
      assert.deepEqual(JSON.parse(await readFile(project(), 'utf8')).cables, assigned.cables);
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
}
