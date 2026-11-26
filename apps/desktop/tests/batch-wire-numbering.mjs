import { automaticForm } from './automatic-form.mjs';
/** Real captured numbering previews preserve exact strings, selection and project history. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
export function registerBatchWireNumbering({ page, until, project, replaceProject, baseline }) {
  const ids = [1, 2, 3, 4].map((n) => `00000000000000000000000000d2000${n}`);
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
  const dialog = (p) => p.getByRole('dialog', { name: 'Number wires', exact: true });
  const field = (p, name) => dialog(p).getByRole('textbox', { name, exact: true });
  const preview = (p) => automaticForm(dialog(p));
  const ready = (p) =>
    until(
      async () =>
        !(await dialog(p).getByRole('button', { name: 'Apply numbers', exact: true }).isDisabled()),
    );
  const row = (p, id) => dialog(p).locator(`[data-numbering-conductor="${id}"]`);
  const select = async (p, count) => {
    for (let i = 0; i < count; i++)
      await p
        .locator(`.tree button[data-object="conductor:${ids[i]}"]`)
        .click(i ? { modifiers: ['Shift'] } : {});
    await p.getByText(`${count} SELECTED`, { exact: true }).waitFor();
  };
  const open = async (p) => {
    const menu = p
      .locator('.menubar .menu')
      .filter({ has: p.locator('summary', { hasText: /^Edit$/ }) });
    await menu.locator('summary').click();
    await menu.getByRole('button', { name: 'Number wires…', exact: true }).click();
    await dialog(p).waitFor();
  };
  const save = async (p) => {
    await p.getByRole('button', { name: 'Save project', exact: true }).click();
    await until(async () => !(await snapshot(p)).dirty);
    return JSON.parse(await readFile(project(), 'utf8'));
  };
  const seed = (numbers) => {
    const p = structuredClone(baseline());
    p.schema_version = 21;
    p.conductors.push(...ids.map((id) => ({ id, a: null, b: null })));
    p.conductors.sort((a, b) => a.id.localeCompare(b.id));
    p.wire_numbers = numbers.map(([index, number]) => ({ conductor: ids[index], number }));
    return p;
  };

  test('Batch numbering captures real conductors, rejects collisions and invalid previews, preserves exact large integers and reopens offline', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const seeded = seed([
      [0, 'Keep'],
      [3, 'W001'],
    ]);
    await replaceProject(seeded);
    const p = await page();
    try {
      await select(p, 3);
      const before = await snapshot(p);
      await open(p);
      await preview(p);
      await until(async () =>
        (await dialog(p).getByRole('alert').innerText()).includes('already assigned'),
      );
      assert.deepEqual((await snapshot(p)).revision, before.revision);
      assert.equal(
        await dialog(p).getByRole('button', { name: 'Apply numbers', exact: true }).isDisabled(),
        true,
      );
      const configure = async () => {
        await field(p, 'Prefix').fill('B');
        await field(p, 'Start').fill('9007199254740993');
        await field(p, 'Minimum digits').fill('1');
        await preview(p);
        await ready(p);
      };
      await configure();
      assert.ok((await row(p, ids[0]).innerText()).includes('Preserved existing'));
      assert.ok((await row(p, ids[1]).innerText()).includes('B9007199254740993'));
      assert.ok((await row(p, ids[2]).innerText()).includes('B9007199254740994'));
      await field(p, 'Start').fill('0');
      await automaticForm(dialog(p));
      assert.equal(
        await dialog(p).getByRole('button', { name: 'Apply numbers', exact: true }).isDisabled(),
        true,
      );
      await preview(p);
      await until(async () =>
        (await dialog(p).getByRole('alert').innerText()).includes('positive'),
      );
      assert.equal(await field(p, 'Start').inputValue(), '0');
      await dialog(p).getByRole('button', { name: 'Cancel', exact: true }).click();
      await dialog(p).waitFor({ state: 'hidden' });
      assert.deepEqual((await snapshot(p)).revision, before.revision);
      await open(p);
      await configure();
      await dialog(p).getByRole('button', { name: 'Apply numbers', exact: true }).click();
      await dialog(p).waitFor({ state: 'hidden' });
      const applied = await snapshot(p);
      assert.deepEqual(applied.scene, before.scene);
      await p.locator('.quick-access [data-action="document.undo"]').click();
      await until(async () => !(await snapshot(p)).dirty);
      await p.locator('.quick-access [data-action="document.redo"]').click();
      await until(async () => (await snapshot(p)).dirty);
      const saved = await save(p);
      assert.deepEqual(saved.wire_numbers, [
        { conductor: ids[0], number: 'Keep' },
        { conductor: ids[1], number: 'B9007199254740993' },
        { conductor: ids[2], number: 'B9007199254740994' },
        { conductor: ids[3], number: 'W001' },
      ]);
      assert.deepEqual(saved.conductors, seeded.conductors);
      assert.deepEqual(saved.drawing, seeded.drawing);
      // A fresh fill review is a no-op, and does not add an undo entry.
      await open(p);
      await preview(p);
      await ready(p);
      await dialog(p).getByText('0 number(s) will change', { exact: false }).waitFor();
      const revision = (await snapshot(p)).revision;
      await dialog(p).getByRole('button', { name: 'Apply numbers', exact: true }).click();
      await dialog(p).waitFor({ state: 'hidden' });
      assert.deepEqual((await snapshot(p)).revision, revision);
      await p.close();
      await replaceProject(saved);
      const reopened = await page();
      try {
        await select(reopened, 3);
        await open(reopened);
        assert.ok((await row(reopened, ids[1]).innerText()).includes('B9007199254740993'));
        await dialog(reopened).getByRole('button', { name: 'Cancel', exact: true }).click();
        assert.deepEqual(reopened.errors, []);
      } finally {
        await reopened.close();
      }
      assert.deepEqual(p.errors, []);
    } finally {
      if (!p.isClosed()) await p.close();
      await replaceProject(original);
    }
  });

  test('Replacement batch swaps existing numbers atomically and protects IME, captured selection and one-step undo', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const seeded = seed([
      [0, 'W002'],
      [1, 'W001'],
    ]);
    await replaceProject(seeded);
    const p = await page();
    try {
      await select(p, 2);
      const before = await snapshot(p);
      await open(p);
      await preview(p);
      await ready(p);
      assert.ok((await row(p, ids[0]).innerText()).includes('Preserved existing'));
      await field(p, 'Prefix').dispatchEvent('compositionstart');
      assert.equal(
        await dialog(p).getByRole('button', { name: 'Apply numbers', exact: true }).isDisabled(),
        true,
      );
      await field(p, 'Prefix').press('Escape');
      assert.equal(await dialog(p).isVisible(), true);
      await field(p, 'Prefix').dispatchEvent('compositionend');
      await dialog(p)
        .getByRole('checkbox', { name: 'Replace existing numbers', exact: true })
        .check();
      await automaticForm(dialog(p));
      assert.equal(
        await dialog(p).getByRole('button', { name: 'Apply numbers', exact: true }).isDisabled(),
        false,
      );
      await preview(p);
      await ready(p);
      assert.equal(await row(p, ids[0]).locator('td').nth(2).innerText(), 'W001');
      assert.equal(await row(p, ids[1]).locator('td').nth(2).innerText(), 'W002');
      await dialog(p).getByRole('button', { name: 'Apply numbers', exact: true }).click();
      await dialog(p).waitFor({ state: 'hidden' });
      const saved = await save(p);
      assert.deepEqual(saved.wire_numbers, [
        { conductor: ids[0], number: 'W001' },
        { conductor: ids[1], number: 'W002' },
      ]);
      assert.deepEqual((await snapshot(p)).scene, before.scene);
      await p.locator('.quick-access [data-action="document.undo"]').click();
      await until(async () => (await snapshot(p)).dirty);
      const restored = await save(p);
      assert.deepEqual(restored.wire_numbers, seeded.wire_numbers);
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
  test('one Apply waits for delayed automatic numbering and commits only the final exact fields', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    await replaceProject(seed([]));
    const p = await page();
    try {
      await select(p, 2);
      const before = await snapshot(p);
      await p.route('**/bridge', async (route) => {
        const r = route.request().postDataJSON();
        if (r?.type === 'wire_numbering' && r.request.operation === 'preview')
          await new Promise((resolve) => setTimeout(resolve, 120));
        await route.continue();
      });
      await open(p);
      assert.equal(
        await dialog(p)
          .getByRole('button', { name: /^Preview/ })
          .count(),
        0,
      );
      await field(p, 'Prefix').fill('Exact');
      await field(p, 'Start').fill('9007199254740993');
      await dialog(p).getByRole('button', { name: 'Apply numbers', exact: true }).click();
      await dialog(p).waitFor({ state: 'hidden' });
      await p.unroute('**/bridge');
      const saved = await save(p);
      assert.deepEqual(saved.wire_numbers, [
        { conductor: ids[0], number: 'Exact9007199254740993' },
        { conductor: ids[1], number: 'Exact9007199254740994' },
      ]);
      await p.locator('.quick-access [data-action="document.undo"]').click();
      await until(
        async () =>
          JSON.stringify((await snapshot(p)).scene) === JSON.stringify(before.scene) &&
          (await snapshot(p)).dirty,
      );
      assert.deepEqual((await save(p)).wire_numbers ?? [], []);
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
}
