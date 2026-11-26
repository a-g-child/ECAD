import { automaticForm } from './automatic-form.mjs';
/** Pending spare identities are stable; physical objects appear only on explicit Apply. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
export function registerSpareCores({ page, until, project, replaceProject, baseline }) {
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
  test('New cable spare cores retain preview identities and create exact free-ended conductors only on Apply', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    await replaceProject(structuredClone(baseline()));
    const p = await page({ electrical: false });
    try {
      const stored = JSON.parse(await readFile(project(), 'utf8'));
      const source = stored.cables[0];
      const before = await snapshot(p);
      const dialog = p.getByRole('dialog', { name: 'Cables and cores', exact: true });
      const open = async () => {
        const menu = p
          .locator('.menubar .menu')
          .filter({ has: p.locator('summary', { hasText: /^Edit$/ }) });
        await menu.locator('summary').click();
        await menu.getByRole('button', { name: 'Cables and cores…', exact: true }).click();
        await dialog.waitFor();
        await dialog.getByRole('combobox', { name: 'Cable', exact: true }).selectOption(source.id);
      };
      const count = dialog.getByRole('textbox', { name: 'New spare cores', exact: true });
      const preview = async (n) => {
        await count.fill(n);
        await automaticForm(dialog);
      };
      const ready = () =>
        until(
          async () =>
            !(await dialog
              .getByRole('button', { name: 'Apply cable changes', exact: true })
              .isDisabled()),
        );
      const ids = async () =>
        (
          await dialog
            .locator('p')
            .filter({ hasText: /^New unterminated conductor / })
            .allTextContents()
        ).map((t) => t.replace('New unterminated conductor ', ''));
      await open();
      assert.equal(await count.inputValue(), '0');
      await preview('2');
      await ready();
      const first = await ids();
      assert.equal(first.length, 2);
      await automaticForm(dialog);
      await ready();
      assert.deepEqual(await ids(), first);
      await preview('1');
      await ready();
      assert.ok(first.includes((await ids())[0]));
      await preview('3');
      await ready();
      const grown = await ids();
      assert.equal(grown.length, 3);
      assert.ok(first.every((id) => grown.includes(id)));
      await preview('129');
      await until(async () => (await dialog.getByRole('alert').innerText()).includes('128'));
      assert.equal(
        await dialog.getByRole('button', { name: 'Apply cable changes', exact: true }).isDisabled(),
        true,
      );
      assert.deepEqual((await snapshot(p)).objects, before.objects);
      await preview('2');
      await ready();
      assert.deepEqual(await ids(), first);
      await dialog.getByRole('button', { name: 'Cancel', exact: true }).click();
      await dialog.waitFor({ state: 'hidden' });
      assert.deepEqual((await snapshot(p)).objects, before.objects);
      assert.deepEqual((await snapshot(p)).revision, before.revision);
      await open();
      await preview('2');
      await ready();
      const accepted = await ids();
      assert.ok(accepted.every((id) => !first.includes(id)));
      await dialog.getByRole('button', { name: 'Apply cable changes', exact: true }).click();
      await dialog.waitFor({ state: 'hidden' });
      const after = await snapshot(p);
      assert.deepEqual(after.scene, before.scene);
      const save = async () => {
        await p.locator('.quick-access [data-action="document.save"]').click();
        await until(async () => !(await snapshot(p)).dirty);
      };
      await save();
      const saved = JSON.parse(await readFile(project(), 'utf8'));
      assert.equal(saved.conductors.length, stored.conductors.length + 2);
      for (const id of accepted) {
        assert.deepEqual(
          saved.conductors.find((c) => c.id === id),
          { id, a: null, b: null },
        );
      }
      assert.deepEqual(
        saved.cables.find((c) => c.id === source.id).conductors,
        [...source.conductors, ...accepted].sort(),
      );
      assert.deepEqual(saved.drawing, stored.drawing);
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
      assert.equal(await count.inputValue(), '0');
      for (const id of accepted) {
        assert.equal(
          await dialog
            .getByRole('checkbox', { name: `Include core ${id}`, exact: true })
            .isChecked(),
          true,
        );
      }
      await dialog.getByRole('button', { name: 'Cancel', exact: true }).click();
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
}
