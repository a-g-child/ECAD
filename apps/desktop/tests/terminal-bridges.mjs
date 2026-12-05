import { automaticForm } from './automatic-form.mjs';
/** Installed bridge membership through the real Rust host, history and offline save. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
export function registerTerminalBridges({ page, until, project, replaceProject, baseline }) {
  const id = (n) => n.toString(16).padStart(32, '0');
  const terminals = [id(0xd40001), id(0xd40002), id(0xd40003)];
  const dialog = (p) => p.getByRole('dialog', { name: 'Terminal bridges', exact: true });
  const button = (p, name) => dialog(p).getByRole('button', { name, exact: true });
  const member = (p, n) =>
    dialog(p).getByRole('checkbox', { name: `Bridge terminal ${terminals[n]}`, exact: true });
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
    await menu.getByRole('button', { name: 'Terminal bridges…', exact: true }).click();
    await dialog(p).waitFor();
  };
  const preview = async (p) => {
    await automaticForm(dialog(p));
    await until(async () => !(await button(p, 'Apply bridge change').isDisabled()));
  };
  const apply = async (p) => {
    await button(p, 'Apply bridge change').click();
    await dialog(p).waitFor({ state: 'hidden' });
  };
  const save = async (p) => {
    await p.getByRole('button', { name: 'Save project', exact: true }).click();
    await until(async () => !(await snapshot(p)).dirty);
    return JSON.parse(await readFile(project(), 'utf8'));
  };
  const seed = () => {
    const p = structuredClone(baseline());
    for (const [n, terminal] of terminals.entries())
      p.devices.push({
        id: id(0xd40100 + n),
        designation: `B${n + 1}`,
        terminals: [{ id: terminal, number: '1' }],
        subsystem: null,
      });
    p.devices.sort((a, b) => a.id.localeCompare(b.id));
    return p;
  };
  test('Terminal bridge creation, replacement, removal and CSV preserve wires and exact history', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const seeded = seed();
    await replaceProject(seeded);
    const p = await page();
    try {
      await open(p);
      await member(p, 0).check();
      await member(p, 1).check();
      await preview(p);
      await apply(p);
      const saved = await save(p);
      assert.equal(saved.schema_version, 25);
      const bridge = saved.terminal_bridges[0];
      assert.deepEqual(bridge.terminals, terminals.slice(0, 2));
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
        .getByRole('button', { name: 'Export terminal bridges CSV', exact: true })
        .click();
      const output = await download;
      assert.equal(output.suggestedFilename(), 'terminal-bridges.csv');
      const csv = await readFile(await output.path(), 'utf8');
      assert.ok(csv.includes(bridge.id));
      assert.ok(csv.includes(terminals[0]));
      assert.equal(csv.trim().split('\n').length, 3);
      await open(p);
      await dialog(p)
        .getByRole('combobox', { name: 'Installed bridge', exact: true })
        .selectOption(bridge.id);
      await member(p, 1).uncheck();
      await member(p, 2).check();
      await preview(p);
      await apply(p);
      assert.deepEqual((await save(p)).terminal_bridges[0].terminals, [terminals[0], terminals[2]]);
      await p.locator('.quick-access [data-action="document.undo"]').click();
      await until(async () => (await snapshot(p)).dirty);
      assert.deepEqual((await save(p)).terminal_bridges, [bridge]);
      await p.locator('.quick-access [data-action="document.redo"]').click();
      await until(async () => (await snapshot(p)).dirty);
      await save(p);
      await open(p);
      await dialog(p)
        .getByRole('combobox', { name: 'Installed bridge', exact: true })
        .selectOption(bridge.id);
      await button(p, 'Remove bridge').click();
      await dialog(p).waitFor({ state: 'hidden' });
      assert.equal((await save(p)).terminal_bridges, undefined);
      await replaceProject(saved);
      await p.reload();
      await open(p);
      await dialog(p)
        .getByRole('combobox', { name: 'Installed bridge', exact: true })
        .selectOption(bridge.id);
      assert.equal(await member(p, 0).isChecked(), true);
      assert.equal(await member(p, 1).isChecked(), true);
      await button(p, 'Cancel').click();
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
  test('Terminal bridge invalid previews and edited membership cannot apply and cancel leaves history untouched', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    await replaceProject(seed());
    const p = await page();
    try {
      const before = await snapshot(p);
      await open(p);
      await member(p, 0).check();
      await automaticForm(dialog(p));
      await until(async () => !!(await dialog(p).getByRole('alert').innerText()));
      assert.equal(await button(p, 'Apply bridge change').isDisabled(), true);
      assert.equal(await member(p, 0).isChecked(), true);
      await member(p, 1).check();
      await preview(p);
      await member(p, 2).check();
      await automaticForm(dialog(p));
      assert.equal(await button(p, 'Apply bridge change').isEnabled(), true);
      await dialog(p).evaluate((node) =>
        node.dispatchEvent(new CompositionEvent('compositionstart', { bubbles: true })),
      );
      assert.equal(await button(p, 'Apply bridge change').isDisabled(), true);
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
