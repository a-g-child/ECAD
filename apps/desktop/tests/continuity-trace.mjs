import { activeSheetId } from './sheet-navigation.mjs';
/** Continuity UI exposes typed declarations without creating wires or inferring screen-core contact. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { menuCommand } from './command-surface.mjs';
export function registerContinuityTrace({ page, until, project, replaceProject, baseline }) {
  const id = (n) => n.toString(16).padStart(32, '0'),
    device = id(0xea0001),
    cable = id(0xea0002),
    core = id(0xea0003),
    wire = id(0xea0004),
    anchor = id(0xea0005);
  const terminal = (n) => id(0xea0010 + n);
  const observe = (p) =>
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
  function seed() {
    const data = structuredClone(baseline());
    data.schema_version = Math.max(data.schema_version, 26);
    data.devices.push({
      id: device,
      designation: 'TRACE-X',
      subsystem: null,
      terminals: [1, 2, 3, 4, 5, 6].map((n) => ({ id: terminal(n), number: String(n) })),
      internal_links: [{ id: id(1), terminals: [terminal(1), terminal(2)] }],
    });
    data.terminal_bridges ??= [];
    data.terminal_bridges.push({
      id: id(0xea0030),
      subsystem: null,
      terminals: [terminal(2), terminal(3)],
    });
    data.conductors.push(
      { id: core, a: null, b: null },
      { id: wire, a: terminal(5), b: terminal(6) },
    );
    data.cables.push({
      id: cable,
      designation: 'TRACE-W',
      a: { kind: 'device', id: device },
      b: { kind: 'device', id: device },
      conductors: [core],
      structure: {
        pairs: [],
        shields: [{ id: id(1), cores: [core] }],
        bonds: [
          { id: id(1), shield: id(1), end: 'a', terminal: terminal(3) },
          { id: id(2), shield: id(1), end: 'b', terminal: terminal(5) },
        ],
      },
    });
    data.drawing.anchors.push({
      ...structuredClone(data.drawing.anchors[0]),
      id: anchor,
      terminal: terminal(3),
      position_um: [0, 30000],
    });
    data.sheets.push({
      ...structuredClone(data.sheets[0]),
      id: id(2),
      number: 'S2',
      title: 'Continuity detail',
    });
    data.drawing_documents[0].sheets.push(id(2));
    for (const field of ['devices', 'conductors', 'cables'])
      data[field].sort((a, b) => a.id.localeCompare(b.id));
    return data;
  }
  test('continuity distinguishes links bridges screen bonds and physical wires, locates real participants and refreshes its original seed', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    await replaceProject(seed());
    const p = await page();
    try {
      await p.locator(`.tree-item[data-object="terminal:${terminal(1)}"]`).click();
      const before = await observe(p);
      await menuCommand(p, 'Reports', 'reports.continuity');
      const panel = p.locator('.report-pane');
      await panel.getByText('Continuity trace', { exact: true }).waitFor();
      assert.equal(await panel.locator('[data-trace-member]').count(), 6);
      assert.equal(await panel.locator('[data-continuity-relation]').count(), 6);
      assert.equal(await panel.locator('[data-relation-kind="screen_port"]').count(), 2);
      assert.equal(await panel.locator(`[data-trace-member="conductor:${core}"]`).count(), 0);
      const bridge = panel.locator('[data-relation-kind="terminal_bridge"]');
      const participant = bridge.locator(`[data-trace-participant="terminal:${terminal(3)}"]`);
      await participant
        .getByRole('button', { name: 'Locate on S2 · Continuity detail', exact: true })
        .click();
      await until(async () => (await activeSheetId(p)) === id(2));
      assert.equal(
        await p.locator('.tree-item.selected').getAttribute('data-object'),
        `anchor:${anchor}`,
      );
      assert.deepEqual((await observe(p)).revision, before.revision);
      await p.locator(`.tree-item[data-object="terminal:${terminal(1)}"]`).click();
      await menuCommand(p, 'Reports', 'reports.trace');
      await panel.getByText('Physical connection trace', { exact: true }).waitFor();
      assert.equal(await panel.locator('[data-trace-member]').count(), 1);
      assert.equal(await panel.locator('[data-continuity-relation]').count(), 0);
      await menuCommand(p, 'Reports', 'reports.continuity');
      await panel.getByText('Continuity trace', { exact: true }).waitFor();
      await p.locator(`.tree-item[data-object="conductor:${wire}"]`).click();
      const number = p.getByRole('textbox', { name: 'Wire number', exact: true });
      await number.fill('00073');
      await number.press('Enter');
      await panel
        .getByText('The document changed. Refresh this trace to show current connections.', {
          exact: true,
        })
        .waitFor();
      const requests = [];
      p.on('request', (r) => {
        if (r.url().endsWith('/bridge') && r.method() === 'POST') requests.push(r.postDataJSON());
      });
      await panel.getByRole('button', { name: 'Refresh trace', exact: true }).click();
      await panel.getByText('Wire 00073', { exact: true }).waitFor();
      assert.equal(await panel.locator('[data-continuity-relation]').count(), 6);
      const request = requests.find(
        (r) => r.type === 'action' && r.action === 'reports.continuity',
      );
      assert.deepEqual(request.context.selection, [{ kind: 'terminal', id: terminal(1) }]);
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
  test('continuity relationship navigation preserves unfinished properties until explicit revert', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    await replaceProject(seed());
    const p = await page();
    try {
      await p.locator(`.tree-item[data-object="conductor:${wire}"]`).click();
      await menuCommand(p, 'Reports', 'reports.continuity');
      const panel = p.locator('.report-pane');
      await panel.locator('[data-continuity-relation]').first().waitFor();
      const before = await observe(p);
      const number = p.getByRole('textbox', { name: 'Wire number', exact: true });
      await number.fill('PENDING');
      assert.equal(
        await panel.getByRole('button', { name: 'Refresh trace', exact: true }).isDisabled(),
        true,
      );
      assert.equal(
        await panel
          .locator('[data-relation-kind="terminal_bridge"]')
          .getByRole('button', { name: /^Locate on / })
          .first()
          .isDisabled(),
        true,
      );
      assert.deepEqual((await observe(p)).revision, before.revision);
      assert.equal(await number.inputValue(), 'PENDING');
      await number.press('Escape');
      await until(
        async () =>
          !(await panel.getByRole('button', { name: 'Refresh trace', exact: true }).isDisabled()),
      );
      assert.deepEqual((await observe(p)).revision, before.revision);
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
}
