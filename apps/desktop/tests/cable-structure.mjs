import { automaticForm } from './automatic-form.mjs';
/** Real Rust-backed cable construction review, strict references, history and explicit export. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
export function registerCableStructure({ page, until, project, replaceProject, baseline }) {
  const id = (n) => n.toString(16).padStart(32, '0');
  const devices = [id(0xd50101), id(0xd50102)];
  const terminals = [id(0xd50201), id(0xd50202)];
  const cores = [id(0xd50301), id(0xd50302), id(0xd50303)];
  const cable = id(0xd50401);
  const dialog = (p) => p.getByRole('dialog', { name: 'Cables and cores', exact: true });
  const button = (p, name) => dialog(p).getByRole('button', { name, exact: true });
  const select = (p, name) => dialog(p).getByRole('combobox', { name, exact: true });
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
  const seed = () => {
    const p = structuredClone(baseline());
    devices.forEach((device, n) =>
      p.devices.push({
        id: device,
        designation: `CS${n + 1}`,
        subsystem: null,
        terminals: [{ id: terminals[n], number: '1' }],
      }),
    );
    cores.forEach((core) => p.conductors.push({ id: core, a: null, b: null }));
    p.cables.push({
      id: cable,
      designation: 'STRUCTURE-C1',
      a: { kind: 'device', id: devices[0] },
      b: { kind: 'device', id: devices[1] },
      conductors: cores,
    });
    for (const field of ['devices', 'conductors', 'cables'])
      p[field].sort((a, b) => a.id.localeCompare(b.id));
    return p;
  };
  const open = async (p) => {
    const menu = p
      .locator('.menubar .menu')
      .filter({ has: p.locator('summary', { hasText: /^Edit$/ }) });
    await menu.locator('summary').click();
    await menu.getByRole('button', { name: 'Cables and cores…', exact: true }).click();
    await dialog(p).waitFor();
    await select(p, 'Cable').selectOption(cable);
    await dialog(p).locator('summary', { hasText: 'Pairs, screens and bonds' }).click();
  };
  const preview = async (p) => {
    await automaticForm(dialog(p));
    await until(async () => !(await button(p, 'Apply cable changes').isDisabled()));
  };
  const apply = async (p) => {
    await button(p, 'Apply cable changes').click();
    await dialog(p).waitFor({ state: 'hidden' });
  };
  const save = async (p) => {
    await p.getByRole('button', { name: 'Save project', exact: true }).click();
    await until(async () => !(await snapshot(p)).dirty);
    return JSON.parse(await readFile(project(), 'utf8'));
  };
  const draft = async (p) => {
    await button(p, 'Add pair').click();
    await select(p, 'Pair 1 core 1').selectOption(cores[0]);
    await select(p, 'Pair 1 core 2').selectOption(cores[1]);
    await button(p, 'Add screen').click();
    for (const core of cores.slice(0, 2))
      await dialog(p)
        .getByRole('checkbox', { name: `Screen 1 covers ${core}`, exact: true })
        .check();
    const screen = await dialog(p)
      .locator('fieldset legend')
      .filter({ hasText: /^Screen 1 · / })
      .innerText();
    const screenId = screen.split(' · ')[1];
    for (const [n, end] of ['a', 'b'].entries()) {
      await button(p, 'Add screen bond').click();
      await select(p, `Bond ${n + 1} screen`).selectOption(screenId);
      await select(p, `Bond ${n + 1} end`).selectOption(end);
      await select(p, `Bond ${n + 1} terminal`).selectOption(terminals[n]);
    }
  };
  test('Cable structure reviews pairs, screens and bonds, exports explicit rows and retains exact physical wiring', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const seeded = seed();
    await replaceProject(seeded);
    const p = await page();
    try {
      await open(p);
      await draft(p);
      assert.equal(
        await p.getByRole('textbox', { name: 'Cable designation', exact: true }).isDisabled(),
        true,
      );
      await preview(p);
      await apply(p);
      const saved = await save(p);
      assert.equal(saved.schema_version, 26);
      const body = saved.cables.find((c) => c.id === cable);
      assert.deepEqual(body.structure.pairs[0].cores, cores.slice(0, 2));
      assert.equal(body.structure.bonds.length, 2);
      assert.deepEqual(saved.conductors, seeded.conductors);
      assert.deepEqual(saved.wire_numbers, seeded.wire_numbers);
      assert.deepEqual(saved.drawing, seeded.drawing);
      const reports = p
        .locator('.menubar .menu')
        .filter({ has: p.locator('summary', { hasText: /^Reports$/ }) });
      await reports.locator('summary').click();
      await reports.getByRole('button', { name: 'Export CSV', exact: true }).click();
      const download = p.waitForEvent('download');
      await reports
        .getByRole('button', { name: 'Export cable structure CSV', exact: true })
        .click();
      const output = await download;
      assert.equal(output.suggestedFilename(), 'cable-structure.csv');
      const csv = await readFile(await output.path(), 'utf8');
      assert.ok(csv.includes('screen_port'));
      assert.ok(csv.includes('pair_member'));
      assert.ok(csv.includes('screen_bond'));
      assert.ok(csv.includes(terminals[1]));
      await p.locator('.quick-access [data-action="document.undo"]').click();
      await until(async () => (await snapshot(p)).dirty);
      assert.equal((await save(p)).cables.find((c) => c.id === cable).structure, undefined);
      await p.locator('.quick-access [data-action="document.redo"]').click();
      await until(async () => (await snapshot(p)).dirty);
      assert.deepEqual(
        (await save(p)).cables.find((c) => c.id === cable),
        body,
      );
      await replaceProject(saved);
      await p.reload();
      await open(p);
      // Persisted bonds are ordered by stable identity, not their creation row.
      const reopened = await Promise.all(
        [1, 2].map(async (n) => ({
          end: await select(p, `Bond ${n} end`).inputValue(),
          terminal: await select(p, `Bond ${n} terminal`).inputValue(),
        })),
      );
      assert.deepEqual(
        reopened.sort((a, b) => a.end.localeCompare(b.end)),
        [
          { end: 'a', terminal: terminals[0] },
          { end: 'b', terminal: terminals[1] },
        ],
      );
      await select(p, 'Cable end B').selectOption(`device:${devices[0]}`);
      await automaticForm(dialog(p));
      await until(async () => (await dialog(p).getByRole('alert').innerText()).includes('Bond'));
      assert.equal(await button(p, 'Apply cable changes').isDisabled(), true);
      await button(p, 'Cancel').click();
      assert.deepEqual(
        JSON.parse(await readFile(project(), 'utf8')).cables.find((c) => c.id === cable),
        body,
      );
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
  test('Cable structure retains invalid references, revokes edited previews and protects IME and cancellation', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    await replaceProject(seed());
    const p = await page();
    try {
      const before = await snapshot(p);
      await open(p);
      await draft(p);
      await preview(p);
      await button(p, 'Remove screen 1').click();
      await automaticForm(dialog(p));
      assert.equal(await button(p, 'Apply cable changes').isDisabled(), true);
      await automaticForm(dialog(p));
      await until(async () => (await dialog(p).getByRole('alert').innerText()).includes('missing'));
      assert.equal(
        await dialog(p).getByRole('combobox', { name: 'Bond 1 screen', exact: true }).count(),
        1,
      );
      await dialog(p).evaluate((node) =>
        node.dispatchEvent(new CompositionEvent('compositionstart', { bubbles: true })),
      );
      assert.equal(await button(p, 'Apply cable changes').isDisabled(), true);
      await dialog(p).evaluate((node) =>
        node.dispatchEvent(
          new KeyboardEvent('keydown', { key: 'Escape', isComposing: true, bubbles: true }),
        ),
      );
      assert.equal(await dialog(p).isVisible(), true);
      await dialog(p).evaluate((node) =>
        node.dispatchEvent(new CompositionEvent('compositionend', { bubbles: true })),
      );
      await button(p, 'Cancel').click();
      await dialog(p).waitFor({ state: 'hidden' });
      assert.deepEqual((await snapshot(p)).revision, before.revision);
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
}
