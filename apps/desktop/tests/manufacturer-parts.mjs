import { automaticForm } from './automatic-form.mjs';
/** Explicit device part mapping through the real Rust bridge, including retained unfinished fields. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
export function registerManufacturerParts({ page, until, project, replaceProject, baseline }) {
  const id = (n) => n.toString(16).padStart(32, '0'),
    device = id(0xeaa001),
    terminals = [id(0xeaa011), id(0xeaa012)];
  const dialog = (p) => p.getByRole('dialog', { name: 'Manufacturer part mapping', exact: true });
  const field = (p, name) => dialog(p).getByLabel(name, { exact: true });
  const button = (p, name) => dialog(p).getByRole('button', { name, exact: true });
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
        ).ok,
    );
  const open = async (p) => {
    const menu = p
      .locator('.menubar .menu')
      .filter({ has: p.locator('summary', { hasText: /^Edit$/ }) });
    await menu.locator('summary').click();
    await menu.getByRole('button', { name: 'Manufacturer part mapping…', exact: true }).click();
    await dialog(p).waitFor();
    await field(p, 'Real device').selectOption(device);
  };
  const seed = () => {
    const p = structuredClone(baseline());
    p.devices.push({
      id: device,
      designation: 'PART-TEST',
      subsystem: null,
      terminals: [
        { id: terminals[0], number: 'B' },
        { id: terminals[1], number: 'A' },
      ],
    });
    p.devices.sort((a, b) => a.id.localeCompare(b.id));
    return p;
  };
  const save = async (p) => {
    await p.getByRole('button', { name: 'Save project', exact: true }).click();
    await until(async () => !(await snapshot(p)).snapshot.dirty);
    return JSON.parse(await readFile(project(), 'utf8'));
  };
  const preview = async (p) => {
    await automaticForm(dialog(p));
    await automaticForm(dialog(p));
  };
  const declare = async (p) => {
    const options = await field(p, 'Manufacturer part selection').locator('option').all();
    await field(p, 'Manufacturer part selection').selectOption(
      await options[1].getAttribute('value'),
    );
    await field(p, 'Manufacturer').fill('Fictional browser maker');
    await field(p, 'Order code').fill('TEST-ONLY');
    await field(p, 'Declaration source').fill('Local fictional declarations');
    await field(p, 'Part classification').selectOption('connector');
    await field(p, 'Part interface declared').check();
    await field(p, 'Part interface family').fill('Fictional family');
    await field(p, 'Part interface keying').fill('A');
    await field(p, 'Part contact gender').selectOption('socket');
    assert.equal(await field(p, 'Required part classification').inputValue(), '');
    for (let i = 1; i <= 3; i++) {
      await button(p, 'Add part contact').click();
      await field(p, `Part contact ${i} identifier`).fill(`P${i}`);
      await field(p, `Part contact ${i} supports Signal`).check();
      await field(p, `Part contact ${i} maximum voltage (mV)`).fill('18446744073709551615');
      await field(p, `Part contact ${i} maximum current (mA)`).fill('1000');
      assert.equal(await field(p, `Map part contact P${i}`).inputValue(), '');
    }
    await field(p, 'Map part contact P1').selectOption(terminals[1]);
    await field(p, 'Map part contact P2').selectOption(terminals[0]);
    await field(p, 'Map part contact P3').selectOption('spare');
    await field(p, 'Required part classification').selectOption('connector');
    await field(p, 'Required interface declared').check();
    await field(p, 'Required interface family').fill('Fictional family');
    await field(p, 'Required interface keying').fill('A');
    await field(p, 'Required contact gender').selectOption('socket');
    for (const terminal of ['A', 'B']) {
      await field(p, `Terminal ${terminal} required role`).selectOption('signal');
      await field(p, `Terminal ${terminal} required voltage (mV)`).fill('24000');
      await field(p, `Terminal ${terminal} required current (mA)`).fill('1000');
    }
  };
  test('Manufacturer mapping preserves identities, reports mismatches, and saves exact declarations with undo', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8')),
      seeded = seed();
    await replaceProject(seeded);
    const p = await page();
    try {
      await open(p);
      await declare(p);
      await field(p, 'Terminal B required current (mA)').fill('1001');
      await field(p, 'Accept unverified declarations').check();
      await preview(p);
      assert.equal(await button(p, 'Apply part mapping').isDisabled(), true);
      assert.match(await dialog(p).textContent(), /Required current exceeds/);
      await field(p, 'Terminal B required current (mA)').fill('1000');
      await preview(p);
      assert.equal(await button(p, 'Apply part mapping').isDisabled(), false);
      assert.match(await dialog(p).textContent(), /Checked declarations/);
      await button(p, 'Apply part mapping').click();
      await dialog(p).waitFor({ state: 'hidden' });
      const saved = await save(p);
      assert.equal(saved.schema_version, 29);
      assert.equal(saved.manufacturer_parts.sources.length, 1);
      assert.equal(
        saved.manufacturer_parts.sources[0].terminals[0].max_voltage_mv,
        '18446744073709551615',
      );
      const choice = saved.manufacturer_parts.devices.find((d) => d.device === device);
      assert.equal(choice.assignment.mapping.filter((m) => m.terminal === null).length, 1);
      assert.deepEqual(saved.devices, seeded.devices);
      assert.deepEqual(saved.conductors, seeded.conductors);
      assert.deepEqual(saved.drawing, seeded.drawing);
      await p.locator('.quick-access [data-action="document.undo"]').click();
      const undone = await save(p);
      assert.equal(undone.manufacturer_parts, undefined);
      await p.locator('.quick-access [data-action="document.redo"]').click();
      assert.deepEqual((await save(p)).manufacturer_parts, saved.manufacturer_parts);
      await p.reload();
      await open(p);
      assert.equal(await field(p, 'Manufacturer').inputValue(), 'Fictional browser maker');
      assert.equal(await field(p, 'Manufacturer').isDisabled(), true);
      assert.equal(await field(p, 'Map part contact P1').inputValue(), terminals[1]);
      await field(p, 'Manufacturer part selection').selectOption('');
      await preview(p);
      await button(p, 'Apply part mapping').click();
      await dialog(p).waitFor({ state: 'hidden' });
      const unassigned = await save(p);
      assert.equal(unassigned.manufacturer_parts.sources.length, 1);
      assert.equal(
        unassigned.manufacturer_parts.devices.find((d) => d.device === device).assignment,
        null,
      );
      assert.deepEqual(
        unassigned.manufacturer_parts.devices.find((d) => d.device === device).requirements,
        choice.requirements,
      );
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
  test('Manufacturer drafts survive reload, protect IME input and retain explicitly accepted unknown findings', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    await replaceProject(seed());
    const p = await page();
    try {
      await open(p);
      await declare(p);
      await field(p, 'Terminal B required role').selectOption('');
      await preview(p);
      assert.equal(await button(p, 'Apply part mapping').isDisabled(), true);
      assert.match(await dialog(p).textContent(), /Terminal role requirement is unspecified/);
      await field(p, 'Manufacturer').evaluate((input) => {
        input.dispatchEvent(new CompositionEvent('compositionstart', { bubbles: true }));
        input.value = 'Retained fictional maker';
        input.dispatchEvent(new InputEvent('input', { bubbles: true }));
      });
      assert.equal(await field(p, 'Manufacturer').isDisabled(), false);
      assert.equal(await button(p, 'Apply part mapping').isDisabled(), true);
      await p.keyboard.press('Control+Enter');
      assert.equal(await dialog(p).isVisible(), true);
      await field(p, 'Manufacturer').evaluate((input) =>
        input.dispatchEvent(new CompositionEvent('compositionend', { bubbles: true })),
      );
      await field(p, 'Terminal B required voltage (mV)').fill('unfinished exact input');
      await until(async () =>
        (await snapshot(p)).manufacturer_parts?.draft?.state.requirements.terminals.some(
          (t) => t.voltage_mv === 'unfinished exact input',
        ),
      );
      await p.reload();
      await dialog(p).waitFor();
      assert.equal(await field(p, 'Manufacturer').inputValue(), 'Retained fictional maker');
      assert.equal(
        await field(p, 'Terminal B required voltage (mV)').inputValue(),
        'unfinished exact input',
      );
      assert.equal(await button(p, 'Apply part mapping').isDisabled(), true);
      await field(p, 'Terminal B required voltage (mV)').fill('24000');
      await field(p, 'Accept unverified declarations').check();
      await preview(p);
      assert.equal(await button(p, 'Apply part mapping').isDisabled(), false);
      assert.match(await dialog(p).textContent(), /Terminal role requirement is unspecified/);
      await button(p, 'Apply part mapping').click();
      await dialog(p).waitFor({ state: 'hidden' });
      await save(p);
      await open(p);
      await dialog(p).getByText('Current device BOM', { exact: true }).click();
      assert.match(
        await dialog(p).textContent(),
        /PART-TEST: Retained fictional maker TEST-ONLY · Unverified/,
      );
      await button(p, 'Cancel').click();
      await dialog(p).waitFor({ state: 'hidden' });
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
}
