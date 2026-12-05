import { automaticForm } from './automatic-form.mjs';
/** Real classified fan-out authoring, explicit hidden-view removals and offline inventory. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
export function registerJunctionAuthoring({ page, until, project, replaceProject, baseline }) {
  const id = (value) => value.padStart(32, '0');
  const wires = [id('d30001'), id('d30002')];
  const routes = [id('d30011'), id('d30012')];
  const hidden = id('d30020');
  const dialog = (p) => p.getByRole('dialog', { name: 'Create junction or splice', exact: true });
  const field = (p, name) => dialog(p).getByRole('textbox', { name, exact: true });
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
  const open = async (p) => {
    const menu = p
      .locator('.menubar .menu')
      .filter({ has: p.locator('summary', { hasText: /^Edit$/ }) });
    await menu.locator('summary').click();
    await menu.getByRole('button', { name: 'Create junction or splice…', exact: true }).click();
    await dialog(p).waitFor();
  };
  const preview = (p) => automaticForm(dialog(p));
  const ready = (p) =>
    until(
      async () =>
        !(await dialog(p)
          .getByRole('button', { name: 'Create junction or splice', exact: true })
          .isDisabled()),
    );
  const save = async (p) => {
    await p.getByRole('button', { name: 'Save project', exact: true }).click();
    await until(async () => !(await snapshot(p)).dirty);
    return JSON.parse(await readFile(project(), 'utf8'));
  };
  const seed = () => {
    const p = structuredClone(baseline());
    p.schema_version = Math.max(p.schema_version, 21);
    p.conductors.push(...wires.map((id) => ({ id, a: null, b: null })));
    p.conductors.sort((a, b) => a.id.localeCompare(b.id));
    p.wire_numbers ??= [];
    p.wire_numbers.push({ conductor: wires[0], number: 'J-W001' });
    p.wire_numbers.sort((a, b) => a.conductor.localeCompare(b.conductor));
    const view = p.drawing.views[0];
    p.drawing.views.push({ ...structuredClone(view), id: hidden, name: 'Hidden junction view' });
    p.drawing.views.sort((a, b) => a.id.localeCompare(b.id));
    for (const [index, target] of [view.id, hidden].entries())
      p.drawing.routes.push({
        ...structuredClone(p.drawing.routes[0]),
        id: routes[index],
        view: target,
        conductor: wires[0],
        anchors: [null, null],
        points_um: [
          [1000, 1000],
          [15000, 1000],
        ],
        mode: 'orthogonal',
      });
    p.drawing.routes.sort((a, b) => a.id.localeCompare(b.id));
    return p;
  };
  test('Junction authoring reviews every view, preserves physical wires and restores exact routes with one undo', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const seeded = seed();
    await replaceProject(seeded);
    const p = await page();
    try {
      const before = await snapshot(p);
      await open(p);
      assert.equal(
        await dialog(p).getByText('Affected drawing routes', { exact: true }).isVisible(),
        false,
      );
      assert.equal(await dialog(p).getByText(wires[0], { exact: true }).isVisible(), false);
      await dialog(p).getByText('Operation details', { exact: true }).click();
      await dialog(p).getByText(wires[0], { exact: true }).waitFor();
      await dialog(p).getByText('Operation details', { exact: true }).click();
      await dialog(p)
        .getByRole('combobox', { name: 'Connection kind', exact: true })
        .selectOption('splice');
      await field(p, 'Designation').fill('S-100');
      for (const [wire, end] of [
        [wires[0], 'A'],
        [wires[1], 'B'],
      ])
        await dialog(p)
          .locator(`input[type=checkbox][value="${wire}:${end.toLowerCase()}"]`)
          .check();
      await dialog(p)
        .getByRole('checkbox', { name: /Remove route .*J-W001 · Hidden junction view/ })
        .waitFor();
      await preview(p);
      await until(async () =>
        (await dialog(p).getByRole('alert').innerText()).includes('every affected'),
      );
      assert.equal(
        await dialog(p)
          .getByRole('button', { name: 'Create junction or splice', exact: true })
          .isDisabled(),
        true,
      );
      assert.deepEqual((await snapshot(p)).revision, before.revision);
      for (const route of routes)
        await dialog(p).locator(`input[type=checkbox][value="${route}"]`).check();
      await preview(p);
      await ready(p);
      await dialog(p).getByRole('button', { name: 'Cancel', exact: true }).click();
      await dialog(p).waitFor({ state: 'hidden' });
      assert.deepEqual((await snapshot(p)).revision, before.revision);
      await open(p);
      await dialog(p)
        .getByRole('combobox', { name: 'Connection kind', exact: true })
        .selectOption('splice');
      await field(p, 'Designation').fill('S-100');
      for (const [wire, end] of [
        [wires[0], 'A'],
        [wires[1], 'B'],
      ])
        await dialog(p)
          .locator(`input[type=checkbox][value="${wire}:${end.toLowerCase()}"]`)
          .check();
      for (const route of routes)
        await dialog(p).locator(`input[type=checkbox][value="${route}"]`).check();
      await preview(p);
      await ready(p);
      await dialog(p)
        .getByRole('button', { name: 'Create junction or splice', exact: true })
        .click();
      await dialog(p).waitFor({ state: 'hidden' });
      await p.getByText('Splice · S-100', { exact: true }).waitFor();
      const saved = await save(p);
      assert.equal(saved.schema_version, 24);
      const created = saved.devices.find((d) => d.designation === 'S-100');
      assert.equal(created.kind, 'splice');
      assert.equal(created.terminals.length, 1);
      const terminal = created.terminals[0].id;
      assert.equal(saved.conductors.find((c) => c.id === wires[0]).a, terminal);
      assert.equal(saved.conductors.find((c) => c.id === wires[0]).b, null);
      assert.equal(saved.conductors.find((c) => c.id === wires[1]).b, terminal);
      assert.equal(saved.conductors.length, seeded.conductors.length);
      assert.deepEqual(saved.wire_numbers, seeded.wire_numbers);
      assert.ok(!saved.drawing.routes.some((r) => routes.includes(r.id)));
      assert.deepEqual(saved.drawing.anchors, seeded.drawing.anchors);
      const reports = p
        .locator('.menubar .menu')
        .filter({ has: p.locator('summary', { hasText: /^Reports$/ }) });
      await reports.locator('summary').click();
      await reports.getByRole('button', { name: 'Export CSV', exact: true }).click();
      const download = p.waitForEvent('download');
      await reports
        .getByRole('button', { name: 'Export device inventory CSV', exact: true })
        .click();
      const output = await download;
      assert.equal(output.suggestedFilename(), 'device-inventory.csv');
      const csv = await readFile(await output.path(), 'utf8');
      assert.ok(csv.includes('"splice","S-100"'));
      assert.ok(csv.includes(created.id));
      assert.ok(csv.includes(terminal));
      await p.locator('.quick-access [data-action="document.undo"]').click();
      await until(async () => !(await snapshot(p)).objects.some((o) => o.target.id === created.id));
      const undone = await save(p);
      assert.deepEqual(undone.drawing, seeded.drawing);
      await p.locator('.quick-access [data-action="document.redo"]').click();
      await p.getByText('Splice · S-100', { exact: true }).waitFor();
      await save(p);
      await replaceProject(saved);
      await p.reload();
      await p.getByRole('button', { name: 'Electrical explorer', exact: true }).click();
      await p.getByText('Splice · S-100', { exact: true }).waitFor();
      assert.deepEqual(
        JSON.parse(await readFile(project(), 'utf8')).devices.find((d) => d.id === created.id),
        created,
      );
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
  test('Junction authoring protects IME, invalidates edited previews and cancels without changing history', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    await replaceProject(seed());
    const p = await page();
    try {
      const before = await snapshot(p);
      await open(p);
      await field(p, 'Designation').fill('J-200');
      await field(p, 'Designation').evaluate((node) =>
        node.dispatchEvent(new CompositionEvent('compositionstart', { bubbles: true })),
      );
      assert.equal(
        await dialog(p)
          .getByRole('button', { name: 'Create junction or splice', exact: true })
          .isDisabled(),
        true,
      );
      await field(p, 'Designation').evaluate((node) =>
        node.dispatchEvent(
          new KeyboardEvent('keydown', { key: 'Escape', isComposing: true, bubbles: true }),
        ),
      );
      assert.equal(await dialog(p).isVisible(), true);
      await field(p, 'Designation').evaluate((node) =>
        node.dispatchEvent(new CompositionEvent('compositionend', { bubbles: true })),
      );
      await preview(p);
      await ready(p);
      await field(p, 'Designation').fill('');
      await automaticForm(dialog(p));
      assert.equal(
        await dialog(p)
          .getByRole('button', { name: 'Create junction or splice', exact: true })
          .isDisabled(),
        true,
      );
      await preview(p);
      await until(async () => (await dialog(p).getByRole('alert').innerText()).includes('blank'));
      assert.equal(await field(p, 'Designation').inputValue(), '');
      await field(p, 'Designation').press('Escape');
      await dialog(p).waitFor({ state: 'hidden' });
      assert.deepEqual((await snapshot(p)).revision, before.revision);
      await open(p);
      await field(p, 'Designation').fill('J-200');
      await preview(p);
      await ready(p);
      await dialog(p)
        .getByRole('button', { name: 'Create junction or splice', exact: true })
        .click();
      await dialog(p).waitFor({ state: 'hidden' });
      const saved = await save(p);
      const created = saved.devices.find((d) => d.designation === 'J-200');
      assert.equal(created.kind, 'junction');
      assert.equal(
        saved.conductors.some(
          (c) => c.a === created.terminals[0].id || c.b === created.terminals[0].id,
        ),
        false,
      );
      assert.deepEqual(saved.drawing, seed().drawing);
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
}
