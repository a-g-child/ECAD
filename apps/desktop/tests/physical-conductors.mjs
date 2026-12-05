import { automaticForm } from './automatic-form.mjs';
/** Physical properties remain exact while reviewed cable transfers enforce local mark uniqueness. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
export function registerPhysicalConductors({ page, until, project, replaceProject, baseline }) {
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
  test('Physical conductor fields retain exact units and colours, reject marked transfers, undo and reopen offline', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const seeded = structuredClone(baseline());
    const source = seeded.cables[0];
    const first = '00000000000000000000000000d18001';
    const second = '00000000000000000000000000d18002';
    const a = '00000000000000000000000000d18003';
    const b = '00000000000000000000000000d18004';
    seeded.conductors.push({ id: first, a: null, b: null }, { id: second, a: null, b: null });
    seeded.cables.push(
      { ...structuredClone(source), id: a, designation: '-PHYS-A', conductors: [first] },
      { ...structuredClone(source), id: b, designation: '-PHYS-B', conductors: [second] },
    );
    for (const key of ['conductors', 'cables'])
      seeded[key].sort((a, b) => a.id.localeCompare(b.id));
    await replaceProject(seeded);
    const p = await page();
    const initial = await snapshot(p);
    const field = (name) => p.getByRole('textbox', { name, exact: true });
    const selected = async (id) => {
      await p.locator(`.tree button[data-object="conductor:${id}"]`).click();
      await until(
        async () =>
          (await p.locator('[data-inspected-object]').getAttribute('data-inspected-object')) ===
          'conductor:' + id,
      );
    };
    const change = async (name, value) => {
      const before = JSON.stringify((await snapshot(p)).revision);
      await field(name).fill(value);
      await field(name).press('Enter');
      await until(async () => JSON.stringify((await snapshot(p)).revision) !== before);
      await until(async () =>
        (await p.locator('.status-message').innerText()).includes('one undo operation'),
      );
    };
    const dialog = p.getByRole('dialog', { name: 'Cables and cores', exact: true });
    const transfer = async () => {
      const menu = p
        .locator('.menubar .menu')
        .filter({ has: p.locator('summary', { hasText: /^Edit$/ }) });
      await menu.locator('summary').click();
      await menu.getByRole('button', { name: 'Cables and cores…', exact: true }).click();
      await dialog.waitFor();
      await dialog.getByRole('combobox', { name: 'Cable', exact: true }).selectOption(b);
      await dialog.getByRole('checkbox', { name: `Include core ${first}`, exact: true }).check();
      await dialog
        .getByRole('checkbox', { name: `Approve transfer ${first}`, exact: true })
        .check();
      await automaticForm(dialog);
    };
    try {
      await selected(first);
      await change('Core mark', '001');
      const beforeColours = JSON.stringify((await snapshot(p)).revision);
      await field('Physical colour 1').fill('green, pale');
      await field('Physical colour 2').fill('yellow Ω');
      await field('Physical colour 2').press('Enter');
      await until(async () => JSON.stringify((await snapshot(p)).revision) !== beforeColours);
      await change('Nominal area (mm²)', '0.750000');
      await until(async () => (await field('Nominal area (mm²)').inputValue()) === '0.75');
      const valid = await snapshot(p);
      await field('Nominal area (mm²)').fill('1e3');
      await field('Nominal area (mm²)').press('Enter');
      await until(async () =>
        (await p.locator('.status-message').innerText()).includes('positive area'),
      );
      assert.equal(await field('Nominal area (mm²)').inputValue(), '1e3');
      assert.deepEqual((await snapshot(p)).revision, valid.revision);
      await field('Nominal area (mm²)').press('Escape');
      await until(async () => (await field('Nominal area (mm²)').inputValue()) === '0.75');
      await selected(second);
      await change('Core mark', '001');
      const beforeConflict = (await snapshot(p)).revision;
      await transfer();
      await until(async () => (await dialog.getByRole('alert').innerText()).includes('Core mark'));
      assert.equal(
        await dialog.getByRole('button', { name: 'Apply cable changes', exact: true }).isDisabled(),
        true,
      );
      assert.deepEqual((await snapshot(p)).revision, beforeConflict);
      await dialog.getByRole('button', { name: 'Cancel', exact: true }).click();
      await dialog.waitFor({ state: 'hidden' });
      await selected(first);
      await change('Core mark', '002');
      await transfer();
      await until(
        async () =>
          !(await dialog
            .getByRole('button', { name: 'Apply cable changes', exact: true })
            .isDisabled()),
      );
      await dialog.getByRole('button', { name: 'Apply cable changes', exact: true }).click();
      await dialog.waitFor({ state: 'hidden' });
      const assigned = await snapshot(p);
      assert.deepEqual(assigned.scene, initial.scene);
      await p.locator('.quick-access [data-action="document.undo"]').click();
      await until(
        async () =>
          JSON.stringify((await snapshot(p)).objects) !== JSON.stringify(assigned.objects),
      );
      await p.locator('.quick-access [data-action="document.redo"]').click();
      await until(
        async () =>
          JSON.stringify((await snapshot(p)).objects) === JSON.stringify(assigned.objects),
      );
      await p.getByRole('button', { name: 'Save project', exact: true }).click();
      await until(async () => !(await snapshot(p)).dirty);
      const saved = JSON.parse(await readFile(project(), 'utf8'));
      assert.equal(saved.schema_version, 22);
      const physical = saved.conductors.find((c) => c.id === first).physical;
      assert.deepEqual(physical, {
        core_mark: '002',
        colours: ['green, pale', 'yellow Ω'],
        nominal_area_um2: '750000',
      });
      assert.deepEqual(saved.cables.find((c) => c.id === a).conductors, []);
      assert.deepEqual(saved.cables.find((c) => c.id === b).conductors, [first, second]);
      assert.deepEqual(saved.drawing, seeded.drawing);
      await p.close();
      await replaceProject(saved);
      const reopened = await page();
      try {
        await reopened.locator(`.tree button[data-object="conductor:${first}"]`).click();
        await until(
          async () =>
            (await reopened
              .locator('[data-inspected-object]')
              .getAttribute('data-inspected-object')) ===
            'conductor:' + first,
        );
        assert.equal(
          await reopened
            .getByRole('textbox', { name: 'Physical colour 1', exact: true })
            .inputValue(),
          'green, pale',
        );
        assert.equal(
          await reopened
            .getByRole('textbox', { name: 'Physical colour 2', exact: true })
            .inputValue(),
          'yellow Ω',
        );
        assert.equal(
          await reopened
            .getByRole('textbox', { name: 'Nominal area (mm²)', exact: true })
            .inputValue(),
          '0.75',
        );
        const menu = reopened
          .locator('.menubar .menu')
          .filter({ has: reopened.locator('summary', { hasText: /^Reports$/ }) });
        await menu.locator('summary').click();
        await menu.getByRole('button', { name: 'Export CSV', exact: true }).click();
        await menu.getByRole('button', { name: 'Wire list', exact: true }).click();
        const next = reopened.waitForEvent('download');
        await menu
          .getByRole('button', { name: 'Export wire list CSV with physical fields', exact: true })
          .click();
        const download = await next;
        assert.equal(download.suggestedFilename(), 'wire-list-with-physical-fields.csv');
        const csv = await readFile(await download.path(), 'utf8');
        assert.ok(
          csv.split('\n')[0].endsWith('"core_mark","physical_colours_json","nominal_area_mm2"'),
        );
        assert.ok(csv.includes('green, pale'));
        assert.ok(csv.includes('"0.75"'));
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
}
