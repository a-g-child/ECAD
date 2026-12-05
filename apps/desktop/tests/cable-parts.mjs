import { automaticForm } from './automatic-form.mjs';
/** Real Rust-backed cable declarations, explicit spare-core maps and retained drafts. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
export function registerCableParts({ page, until, project, replaceProject, baseline }) {
  const id = (n) => n.toString(16).padStart(32, '0'),
    devices = [id(0xec1001), id(0xec1002)],
    terminals = [id(0xec1101), id(0xec1102)],
    cores = [id(0xec1201), id(0xec1202), id(0xec1203)],
    cable = id(0xec1301),
    empty = id(0xec1302);
  const dialog = (p) => p.getByRole('dialog', { name: 'Cable part mapping', exact: true }),
    field = (p, name) => dialog(p).getByLabel(name, { exact: true }),
    button = (p, name) => dialog(p).getByRole('button', { name, exact: true });
  const observed = (p) =>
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
        ).ok,
    );
  const seed = () => {
    const p = structuredClone(baseline());
    p.schema_version = 26;
    devices.forEach((d, i) =>
      p.devices.push({
        id: d,
        designation: `CP${i + 1}`,
        subsystem: null,
        terminals: [{ id: terminals[i], number: '1' }],
      }),
    );
    cores.forEach((id, i) =>
      p.conductors.push({
        id,
        a: i < 2 ? terminals[0] : null,
        b: i === 0 ? terminals[1] : null,
        physical: { core_mark: `C${i + 1}`, colours: ['blue'], nominal_area_um2: '750000' },
      }),
    );
    for (const [id, designation, members] of [
      [cable, 'PART-C1', cores],
      [empty, 'PART-EMPTY', []],
    ])
      p.cables.push({
        id,
        designation,
        a: { kind: 'device', id: devices[0] },
        b: { kind: 'device', id: devices[1] },
        conductors: members,
        ...(id === cable
          ? {
              structure: {
                pairs: [{ id: idOf(1), cores: cores.slice(0, 2) }],
                shields: [
                  { id: idOf(1), cores },
                  { id: idOf(2), cores },
                ],
                bonds: [
                  { id: idOf(1), shield: idOf(1), end: 'a', terminal: terminals[0] },
                  { id: idOf(2), shield: idOf(1), end: 'b', terminal: terminals[1] },
                ],
              },
            }
          : {}),
      });
    for (const name of ['devices', 'conductors', 'cables'])
      p[name].sort((a, b) => a.id.localeCompare(b.id));
    return p;
  };
  const idOf = id;
  const open = async (p) => {
    const menu = p
      .locator('.menubar .menu')
      .filter({ has: p.locator('summary', { hasText: /^Edit$/ }) });
    await menu.locator('summary').click();
    await menu.getByRole('button', { name: 'Cable part mapping…', exact: true }).click();
    await dialog(p).waitFor();
    await field(p, 'Real cable').selectOption(cable);
  };
  const preview = async (p) => {
    await automaticForm(dialog(p));
    await automaticForm(dialog(p));
  };
  const save = async (p) => {
    await p.getByRole('button', { name: 'Save project', exact: true }).click();
    await until(async () => !(await observed(p)).snapshot.dirty);
    return JSON.parse(await readFile(project(), 'utf8'));
  };
  const declare = async (p) => {
    await field(p, 'Cable part selection').selectOption(
      await field(p, 'Cable part selection').locator('option').nth(1).getAttribute('value'),
    );
    await field(p, 'Cable manufacturer').fill('Fictional cable maker');
    await field(p, 'Cable order code').fill('CABLE-TEST');
    await field(p, 'Cable declaration source').fill('Local fictional source');
    for (let i = 1; i <= 3; i++) {
      await button(p, 'Add part core').click();
      await field(p, `Part core ${i} reference`).fill(`P${i}`);
      await field(p, `Part core ${i} supports Signal`).check();
      await field(p, `Part core ${i} maximum voltage (mV)`).fill('18446744073709551615');
      await field(p, `Part core ${i} maximum current (mA)`).fill('1000');
      await field(p, `Part core ${i} nominal area (mm²)`).fill('0.75');
      assert.match(await button(p, `Part core P${i}`).innerText(), /Unmapped/);
    }
    await dialog(p)
      .locator('summary')
      .filter({ hasText: /^Core requirements$/ })
      .click();
    assert.equal(await field(p, 'Core C1 required role').inputValue(), '');
    for (const [part, real] of [
      [1, 2],
      [2, 1],
      [3, 3],
    ]) {
      await button(p, 'Part core P' + part).click();
      await button(p, 'Cable conductor C' + real).click();
    }
    for (let i = 1; i <= 3; i++) {
      await field(p, `Core C${i} required role`).selectOption('signal');
      await field(p, `Core C${i} required voltage (mV)`).fill('24000');
      await field(p, `Core C${i} required current (mA)`).fill('1000');
    }
  };
  const construction = async (p) => {
    await field(p, 'Complete part construction declared').check();
    await button(p, 'Add declared pair').click();
    await field(p, 'Declared pair 1 core 1').selectOption({ label: 'P1' });
    await field(p, 'Declared pair 1 core 2').selectOption({ label: 'P2' });
    for (let i = 1; i <= 2; i++) {
      await button(p, 'Add declared screen').click();
      for (let j = 1; j <= 3; j++) await field(p, `Declared screen ${i} covers P${j}`).check();
    }
  };
  test('Cable part mapping checks actual area and screen layers, preserves wiring and saves with exact history', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8')),
      seeded = seed();
    await replaceProject(seeded);
    const p = await page();
    try {
      await open(p);
      await declare(p);
      await construction(p);
      await field(p, 'Part core 1 nominal area (mm²)').fill('1.5');
      await field(p, 'Accept unverified declarations').check();
      await preview(p);
      assert.equal(await button(p, 'Apply part mapping').isDisabled(), true);
      assert.match(await dialog(p).textContent(), /differs from the real physical conductor area/);
      await field(p, 'Part core 1 nominal area (mm²)').fill('0.75');
      await field(p, 'Declared screen 2 covers P3').uncheck();
      await preview(p);
      assert.equal(await button(p, 'Apply part mapping').isDisabled(), true);
      assert.match(await dialog(p).textContent(), /screen coverage or layer count differs/);
      await field(p, 'Declared screen 2 covers P3').check();
      await preview(p);
      assert.equal(await button(p, 'Apply part mapping').isDisabled(), false);
      await button(p, 'Apply part mapping').click();
      await dialog(p).waitFor({ state: 'hidden' });
      const saved = await save(p);
      assert.equal(saved.schema_version, 30);
      assert.deepEqual(saved.conductors, seeded.conductors);
      assert.deepEqual(saved.cables, seeded.cables);
      assert.deepEqual(saved.drawing, seeded.drawing);
      assert.equal(saved.cable_parts.sources[0].cores[0].max_voltage_mv, '18446744073709551615');
      assert.equal(saved.cable_parts.sources[0].cores[0].nominal_area_um2, '750000');
      assert.equal(saved.cable_parts.sources[0].construction.screens.length, 2);
      await p.locator('.quick-access [data-action="document.undo"]').click();
      assert.equal((await save(p)).cable_parts, undefined);
      await p.locator('.quick-access [data-action="document.redo"]').click();
      assert.deepEqual((await save(p)).cable_parts, saved.cable_parts);
      await p.reload();
      await open(p);
      assert.equal(await field(p, 'Cable manufacturer').isDisabled(), true);
      assert.match(await button(p, 'Part core P1').innerText(), /C2/);
      await field(p, 'Cable part selection').selectOption('');
      await preview(p);
      await button(p, 'Apply part mapping').click();
      await dialog(p).waitFor({ state: 'hidden' });
      const unassigned = await save(p);
      assert.equal(unassigned.cable_parts.cables.find((c) => c.cable === cable).assignment, null);
      assert.deepEqual(
        unassigned.cable_parts.cables.find((c) => c.cable === cable).requirements,
        saved.cable_parts.cables.find((c) => c.cable === cable).requirements,
      );
      await open(p);
      await button(p, 'Clear part selection and requirements').click();
      await preview(p);
      await button(p, 'Apply part mapping').click();
      await dialog(p).waitFor({ state: 'hidden' });
      const cleared = await save(p);
      assert.equal(cleared.cable_parts.cables.length, 0);
      assert.equal(cleared.cable_parts.sources.length, 1);
      assert.deepEqual(cleared.cables, seeded.cables);
      assert.deepEqual(cleared.conductors, seeded.conductors);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
  test('Cable part drafts recover exact input, protect composition and retain acknowledged unknowns', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    await replaceProject(seed());
    const p = await page();
    try {
      await open(p);
      await declare(p);
      await preview(p);
      assert.equal(await button(p, 'Apply part mapping').isDisabled(), true);
      assert.match(await dialog(p).textContent(), /Part pair\/screen construction is unspecified/);
      await field(p, 'Cable manufacturer').evaluate((input) => {
        input.dispatchEvent(new CompositionEvent('compositionstart', { bubbles: true }));
        input.value = 'Retained cable maker';
        input.dispatchEvent(new InputEvent('input', { bubbles: true }));
      });
      assert.equal(await field(p, 'Cable manufacturer').isDisabled(), false);
      assert.equal(await button(p, 'Add part core').isDisabled(), true);
      assert.equal(await button(p, 'Apply part mapping').isDisabled(), true);
      await p.keyboard.press('Control+Enter');
      await field(p, 'Cable manufacturer').evaluate((input) =>
        input.dispatchEvent(new CompositionEvent('compositionend', { bubbles: true })),
      );
      await field(p, 'Part core 1 nominal area (mm²)').fill('unfinished exact area');
      await until(async () =>
        (await observed(p)).cable_parts?.draft?.source?.cores.some(
          (c) => c.nominal_area_mm2 === 'unfinished exact area',
        ),
      );
      await p.reload();
      await dialog(p).waitFor();
      assert.equal(await field(p, 'Cable manufacturer').inputValue(), 'Retained cable maker');
      assert.equal(
        await field(p, 'Part core 1 nominal area (mm²)').inputValue(),
        'unfinished exact area',
      );
      await automaticForm(dialog(p));
      assert.equal(await button(p, 'Apply part mapping').isDisabled(), true);
      await field(p, 'Part core 1 nominal area (mm²)').fill('0.75');
      await field(p, 'Accept unverified declarations').check();
      await preview(p);
      assert.equal(await button(p, 'Apply part mapping').isDisabled(), false);
      assert.match(await dialog(p).textContent(), /Part pair\/screen construction is unspecified/);
      await button(p, 'Apply part mapping').click();
      await dialog(p).waitFor({ state: 'hidden' });
      await save(p);
      await open(p);
      await dialog(p).getByText('Current cable BOM', { exact: true }).click();
      assert.match(await dialog(p).textContent(), /Retained cable maker CABLE-TEST · Unverified/);
      assert.match(await dialog(p).textContent(), /PART-EMPTY.*Unassigned/);
      await button(p, 'Cancel').click();
      await dialog(p).waitFor({ state: 'hidden' });
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
  test('Cable mapper pairs 24 physical cores by keyboard and persists each exact conductor', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const seeded = seed();
    const target = seeded.cables.find((c) => c.id === cable);
    delete target.structure;
    target.conductors = [...target.conductors];
    for (let n = 4; n <= 24; n++) {
      const conductor = id(0xec1200 + n);
      seeded.conductors.push({
        id: conductor,
        a: null,
        b: null,
        physical: { core_mark: 'C' + n, colours: ['blue'], nominal_area_um2: '750000' },
      });
      target.conductors.push(conductor);
    }
    await replaceProject(seeded);
    const p = await page();
    try {
      await open(p);
      await field(p, 'Cable part selection').selectOption({ label: 'New local part declaration' });
      await field(p, 'Cable manufacturer').fill('Fixture');
      await field(p, 'Cable order code').fill('24-core');
      await field(p, 'Cable declaration source').fill('Local fixture');
      for (let n = 1; n <= 24; n++) {
        await button(p, 'Add part core').click();
        await field(p, `Part core ${n} reference`).fill('P' + n);
        await field(p, `Part core ${n} supports Signal`).check();
        await field(p, `Part core ${n} nominal area (mm²)`).fill('0.75');
      }
      await dialog(p).getByText('Part declaration', { exact: true }).click();
      for (let n = 1; n <= 24; n++) {
        await button(p, 'Part core P' + n).press('Enter');
        const destination = button(p, 'Cable conductor C' + (25 - n));
        await destination.press('Enter');
        assert.equal(await destination.evaluate((node) => document.activeElement === node), true);
      }
      assert.match(await dialog(p).locator('.reference-mapping legend').innerText(), /24 of 24/);
      await field(p, 'Accept unverified declarations').check();
      await preview(p);
      assert.equal(
        await button(p, 'Apply part mapping').isEnabled(),
        true,
        await dialog(p)
          .locator('[role=alert]')
          .allTextContents()
          .then((v) => v.join(' ')),
      );
      await button(p, 'Apply part mapping').click();
      await dialog(p).waitFor({ state: 'hidden' });
      const saved = await save(p);
      const declaration = saved.cable_parts.sources[0];
      const pairs = saved.cable_parts.cables.find((c) => c.cable === cable).assignment.cores;
      assert.equal(pairs.length, 24);
      await open(p);
      for (let n = 1; n <= 24; n++)
        assert.equal(await button(p, 'Part core P' + n).innerText(), `P${n} · C${25 - n}`);
      assert.equal(declaration.cores.length, 24);
      assert.deepEqual(
        saved.conductors,
        seeded.conductors.toSorted((a, b) => a.id.localeCompare(b.id)),
      );
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
  test('Cable source construction retains deleted-core references instead of silently retargeting them', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    await replaceProject(seed());
    const p = await page();
    try {
      await open(p);
      await declare(p);
      await construction(p);
      await button(p, 'Remove part core 1').click();
      await button(p, 'Add part core').click();
      await field(p, 'Part core 3 reference').fill('Replacement');
      assert.equal(
        await field(p, 'Declared pair 1 core 1').locator('option:checked').textContent(),
        'Removed part core — choose again',
      );
      assert.match(await button(p, 'Part core Replacement').innerText(), /Unmapped/);
      await preview(p);
      assert.equal(await button(p, 'Apply part mapping').isDisabled(), true);
      await button(p, 'Cancel').click();
      await dialog(p).waitFor({ state: 'hidden' });
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
}
