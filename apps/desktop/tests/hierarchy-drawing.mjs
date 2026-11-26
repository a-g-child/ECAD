import { activeSheetId, openProjectSheet } from './sheet-navigation.mjs';
/** Real hierarchy/cable/detail navigation and exact sheet-owned layout authoring. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
export function registerHierarchyDrawing({ page, until, project, replaceProject, baseline }) {
  const id = (n) => n.toString(16).padStart(32, '0');
  const sheets = [id(0xe60101), id(0xe60102), id(0xe60103)],
    views = [id(0xe60201), id(0xe60202), id(0xe60203)];
  const subs = [id(0xe60301), id(0xe60302)],
    devices = [id(0xe60401), id(0xe60402), id(0xe60403)];
  const terminals = [id(0xe60501), id(0xe60502), id(0xe60503), id(0xe60504)],
    ports = [id(0xe60601), id(0xe60602), id(0xe60603)];
  const cable = id(0xe60701),
    wires = [id(0xe60801), id(0xe60802)],
    route = id(0xe60901),
    anchors = [id(0xe60911), id(0xe60912)];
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
  const dialog = (p) =>
    p.getByRole('dialog', { name: 'Hierarchy overview and detail', exact: true });
  const menu = async (p, label, name) => {
    const m = p
      .locator('.menubar .menu')
      .filter({ has: p.locator('summary', { hasText: new RegExp(`^${label}$`) }) });
    await m.locator('summary').click();
    await m.getByRole('button', { name, exact: true }).click();
  };
  const open = async (p) => {
    await menu(p, 'Edit', 'Hierarchy overview and detail…');
    await dialog(p).waitFor();
  };
  const show = async (p, index) => {
    await openProjectSheet(p, sheets[index]);
    await until(
      async () => (await p.locator(`[data-hierarchy-sheet="${sheets[index]}"]`).count()) > 0,
    );
  };
  const save = async (p) => {
    await p.getByRole('button', { name: 'Save project', exact: true }).click();
    await until(async () => !(await snapshot(p)).dirty);
    return JSON.parse(await readFile(project(), 'utf8'));
  };
  const seed = () => {
    const p = structuredClone(baseline());
    p.schema_version = 27;
    const base = p.sheets.find((s) => s.kind === 'schematic' && s.placement),
      owner = p.drawing_documents.find((d) => d.sheets.includes(base.id));
    for (let n = 0; n < 3; n++) {
      p.drawing.views.push({
        ...structuredClone(p.drawing.views.find((v) => v.id === base.placement.view)),
        id: views[n],
        name: `Hierarchy view ${n + 1}`,
      });
      const s = {
        ...structuredClone(base),
        id: sheets[n],
        number: `H-${n + 1}`,
        title: ['Hierarchy overview', 'Conveyor detail', 'Other occurrence detail'][n],
        template: structuredClone(base.template),
        placement: {
          ...structuredClone(base.placement),
          view: views[n],
          paper_origin_um: [20000, 20000],
          view_origin_um: [0, 0],
          scale: [1, 1],
        },
      };
      p.sheets.push(s);
      owner.sheets.push(s.id);
    }
    p.sheets = p.drawing_documents.flatMap((d) =>
      d.sheets.map((id) => p.sheets.find((s) => s.id === id)),
    );
    p.subsystems.push(
      { id: subs[0], name: 'H-Conveyor', parent: null },
      { id: subs[1], name: 'H-Conveyor copy', parent: null },
    );
    p.devices.push(
      {
        id: devices[0],
        designation: 'H-Controller',
        subsystem: null,
        terminals: [{ id: terminals[0], number: '1' }],
      },
      {
        id: devices[1],
        designation: 'H-Sensor',
        subsystem: subs[0],
        terminals: [
          { id: terminals[1], number: '1' },
          { id: terminals[3], number: '2' },
        ],
      },
      {
        id: devices[2],
        designation: 'H-Sensor copy',
        subsystem: subs[1],
        terminals: [{ id: terminals[2], number: '1' }],
      },
    );
    p.devices.push({
      id: id(0xe60404),
      designation: 'H-Local',
      subsystem: null,
      terminals: [{ id: id(0xe60505), number: '1' }],
    });
    p.ports.push(
      { id: ports[0], subsystem: subs[0], name: 'H-Signal', terminal: terminals[1] },
      { id: ports[1], subsystem: subs[1], name: 'H-Copy', terminal: terminals[2] },
      { id: ports[2], subsystem: subs[0], name: 'H-Spare', terminal: terminals[3] },
    );
    p.conductors.push(
      { id: wires[0], a: terminals[0], b: terminals[1] },
      { id: wires[1], a: null, b: null },
    );
    p.wire_numbers ??= [];
    p.wire_numbers.push({ conductor: wires[0], number: 'H-W001' });
    p.cables.push({
      id: cable,
      designation: 'H-C1',
      a: { kind: 'device', id: devices[0] },
      b: { kind: 'subsystem', id: subs[0] },
      conductors: wires,
      structure: {
        pairs: [{ id: id(1), cores: wires }],
        shields: [{ id: id(1), cores: wires }],
        bonds: [
          { id: id(1), shield: id(1), end: 'a', terminal: terminals[0] },
          { id: id(2), shield: id(1), end: 'b', terminal: terminals[1] },
        ],
      },
    });
    anchors.forEach((anchor, n) =>
      p.drawing.anchors.push({
        id: anchor,
        view: views[1],
        terminal: terminals[n],
        position_um: [10000 + 40000 * n, 30000],
      }),
    );
    p.drawing.routes.push({
      ...structuredClone(p.drawing.routes[0]),
      id: route,
      view: views[1],
      conductor: wires[0],
      anchors,
      points_um: [
        [10000, 30000],
        [50000, 30000],
      ],
      mode: 'orthogonal',
    });
    p.hierarchy = [
      {
        sheet: sheets[0],
        scope: null,
        nodes: [
          { target: `device:${devices[0]}`, position: [10000, 20000] },
          { target: `subsystem:${subs[0]}`, position: [100000, 20000] },
          { target: `subsystem:${subs[1]}`, position: [100000, 80000] },
        ],
        cables: [{ cable, bends: [[60000, 32000]] }],
        details: [
          { subsystem: subs[0], sheet: sheets[1] },
          { subsystem: subs[1], sheet: sheets[2] },
        ],
        continuations: [
          { port: ports[0], position: [60000, 70000], sheet: sheets[1], target_port: ports[0] },
        ],
      },
      {
        sheet: sheets[1],
        scope: subs[0],
        nodes: [{ target: `device:${devices[1]}`, position: [60000, 60000] }],
        cables: [],
        details: [],
        continuations: [
          { port: ports[0], position: [10000, 60000], sheet: sheets[0], target_port: ports[0] },
        ],
      },
      { sheet: sheets[2], scope: subs[1], nodes: [], cables: [], details: [], continuations: [] },
    ];
    for (const field of ['subsystems', 'devices', 'ports', 'conductors', 'cables'])
      p[field].sort((a, b) => a.id.localeCompare(b.id));
    p.wire_numbers.sort((a, b) => a.conductor.localeCompare(b.conductor));
    for (const field of ['views', 'routes', 'anchors'])
      p.drawing[field].sort((a, b) => a.id.localeCompare(b.id));
    return p;
  };
  test('Hierarchy overview follows real occurrences and core placements and reflects endpoint edits without copying cables', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    await replaceProject(seed());
    const p = await page();
    try {
      await show(p, 0);
      const before = await snapshot(p);
      const detail = p.getByRole('button', { name: 'Open detail H-Conveyor', exact: true });
      await detail.focus();
      await detail.press('t');
      await detail.evaluate((node) => {
        node.dispatchEvent(
          new KeyboardEvent('keydown', { key: 'Enter', repeat: true, bubbles: true }),
        );
        node.dispatchEvent(
          new KeyboardEvent('keydown', { key: 'Enter', isComposing: true, bubbles: true }),
        );
      });
      await detail.press('Enter');
      await until(
        async () => (await p.locator(`[data-hierarchy-sheet="${sheets[1]}"]`).count()) > 0,
      );
      await menu(p, 'Edit', 'Return from hierarchy detail');
      await until(
        async () => (await p.locator(`[data-hierarchy-sheet="${sheets[0]}"]`).count()) > 0,
      );
      const editMenu = p
        .locator('.menubar .menu')
        .filter({ has: p.locator('summary', { hasText: /^Edit$/ }) });
      await editMenu.locator('summary').click();
      assert.equal(
        await editMenu
          .getByRole('button', { name: 'Return from hierarchy detail', exact: true })
          .isDisabled(),
        true,
      );
      await editMenu.locator('summary').click();
      await p.getByRole('button', { name: 'Follow interface H-Signal → H-2', exact: true }).click();
      await until(
        async () => (await p.locator(`[data-hierarchy-sheet="${sheets[1]}"]`).count()) > 0,
      );
      await menu(p, 'Edit', 'Return from hierarchy detail');
      await p.getByRole('button', { name: 'Cable overview H-C1', exact: true }).click();
      const info = p.getByRole('dialog', { name: 'Cable overview detail', exact: true });
      await info
        .getByText('2 real cores · 1 pairs · 1 screens · 2 screen bonds', { exact: true })
        .waitFor();
      await info.getByRole('button', { name: /^Open core placement · H-2/ }).click();
      await until(
        async () => (await p.locator(`[data-object="route:${route}"].selected`).count()) > 0,
      );
      await menu(p, 'Edit', 'Return from hierarchy detail');
      await p.getByRole('button', { name: 'Cable overview H-C1', exact: true }).click();
      await info.getByRole('button', { name: `Review endpoints ${wires[1]}`, exact: true }).click();
      const edit = p.getByRole('dialog', { name: 'Review wire endpoints', exact: true });
      await edit.waitFor();
      await edit.getByRole('combobox', { name: 'Conductor end', exact: true }).selectOption('B');
      await edit
        .getByRole('combobox', { name: 'Target terminal', exact: true })
        .selectOption(terminals[3]);
      await edit.getByRole('button', { name: 'Preview endpoint change', exact: true }).click();
      await until(
        async () =>
          !(await edit
            .getByRole('button', { name: 'Apply endpoint change', exact: true })
            .isDisabled()),
      );
      await edit.getByRole('button', { name: 'Apply endpoint change', exact: true }).click();
      await edit.waitFor({ state: 'hidden' });
      await p.getByRole('button', { name: 'Cable overview H-C1', exact: true }).click();
      await info.getByText(`A: Free → B: H-Sensor:2 · ${terminals[3]}`, { exact: true }).waitFor();
      await info.getByRole('button', { name: 'Close', exact: true }).click();
      const saved = await save(p);
      assert.equal(saved.schema_version, 27);
      assert.equal(saved.conductors.find((c) => c.id === wires[1]).b, terminals[3]);
      assert.equal(saved.cables.filter((c) => c.id === cable).length, 1);
      assert.deepEqual(
        saved.hierarchy,
        seed().hierarchy.sort((a, b) => a.sheet.localeCompare(b.sheet)),
      );
      assert.equal(
        (await snapshot(p)).scene.filter((r) => r.target.kind === 'route' && r.target.id === route)
          .length,
        1,
      );
      await p.locator('.quick-access [data-action="document.undo"]').click();
      await until(async () => (await snapshot(p)).dirty);
      const restored = await save(p);
      assert.equal(restored.conductors.find((c) => c.id === wires[1]).b, null);
      assert.deepEqual(before.hierarchy, (await snapshot(p)).hierarchy);
      await replaceProject(saved);
      await p.reload();
      await show(p, 0);
      await p.getByRole('button', { name: 'Open detail H-Conveyor copy', exact: true }).click();
      await until(
        async () => (await p.locator(`[data-hierarchy-sheet="${sheets[2]}"]`).count()) > 0,
      );
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
  test('Hierarchy layout review retains invalid coordinates, protects IME and restores exact positions and links with undo', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    await replaceProject(seed());
    const p = await page();
    try {
      await show(p, 0);
      const before = await snapshot(p);
      await open(p);
      const x = dialog(p).getByRole('textbox', { name: 'Placement 1 X µm', exact: true });
      await x.fill('9223372036854775807');
      await dialog(p).getByRole('button', { name: 'Preview hierarchy edit', exact: true }).click();
      await until(async () => !!(await dialog(p).getByRole('alert').innerText()));
      assert.equal(await x.inputValue(), '9223372036854775807');
      assert.equal(
        await dialog(p)
          .getByRole('button', { name: 'Apply hierarchy edit', exact: true })
          .isDisabled(),
        true,
      );
      await x.fill('25000');
      await dialog(p).getByRole('button', { name: 'Preview hierarchy edit', exact: true }).click();
      await until(
        async () =>
          !(await dialog(p)
            .getByRole('button', { name: 'Apply hierarchy edit', exact: true })
            .isDisabled()),
      );
      await x.fill('26000');
      assert.equal(
        await dialog(p)
          .getByRole('button', { name: 'Apply hierarchy edit', exact: true })
          .isDisabled(),
        true,
      );
      await x.evaluate((node) =>
        node.dispatchEvent(new CompositionEvent('compositionstart', { bubbles: true })),
      );
      assert.equal(
        await dialog(p)
          .getByRole('button', { name: 'Preview hierarchy edit', exact: true })
          .isDisabled(),
        true,
      );
      await x.evaluate((node) =>
        node.dispatchEvent(
          new KeyboardEvent('keydown', { key: 'Escape', isComposing: true, bubbles: true }),
        ),
      );
      assert.equal(await dialog(p).isVisible(), true);
      await x.evaluate((node) =>
        node.dispatchEvent(new CompositionEvent('compositionend', { bubbles: true })),
      );
      await dialog(p).getByRole('button', { name: 'Cancel', exact: true }).click();
      assert.deepEqual((await snapshot(p)).revision, before.revision);
      await open(p);
      await dialog(p).getByRole('textbox', { name: 'Placement 1 X µm', exact: true }).fill('25000');
      await dialog(p).getByRole('button', { name: 'Preview hierarchy edit', exact: true }).click();
      await until(
        async () =>
          !(await dialog(p)
            .getByRole('button', { name: 'Apply hierarchy edit', exact: true })
            .isDisabled()),
      );
      await dialog(p).getByRole('button', { name: 'Apply hierarchy edit', exact: true }).click();
      await dialog(p).waitFor({ state: 'hidden' });
      const saved = await save(p);
      assert.equal(saved.hierarchy[0].nodes[0].position[0], 25000);
      assert.deepEqual(saved.hierarchy[0].details, seed().hierarchy[0].details);
      await p.locator('.quick-access [data-action="document.undo"]').click();
      await until(async () => (await snapshot(p)).dirty);
      assert.deepEqual((await save(p)).hierarchy[0], seed().hierarchy[0]);
      await p.locator('.quick-access [data-action="document.redo"]').click();
      await until(async () => (await snapshot(p)).dirty);
      assert.deepEqual((await save(p)).hierarchy[0], saved.hierarchy[0]);
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
  test('Hierarchy authoring creates real scopes and interface aliases while rejected moves preserve every drawing', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const seeded = seed();
    await replaceProject(seeded);
    const p = await page();
    const field = (name) => dialog(p).getByRole('combobox', { name, exact: true });
    const preview = async () => {
      await dialog(p).getByRole('button', { name: 'Preview hierarchy edit', exact: true }).click();
      await until(
        async () =>
          !(await dialog(p)
            .getByRole('button', { name: 'Apply hierarchy edit', exact: true })
            .isDisabled()),
      );
    };
    const apply = async () => {
      await dialog(p).getByRole('button', { name: 'Apply hierarchy edit', exact: true }).click();
      await dialog(p).waitFor({ state: 'hidden' });
    };
    try {
      await show(p, 0);
      await open(p);
      await field('Hierarchy operation').selectOption('subsystem');
      await dialog(p)
        .getByRole('textbox', { name: 'Hierarchy name', exact: true })
        .fill('H-New subsystem');
      await preview();
      await apply();
      const created = await save(p);
      const subsystem = created.subsystems.find((s) => s.name === 'H-New subsystem').id;
      await open(p);
      await field('Hierarchy operation').selectOption('move_device');
      await field('Hierarchy device').selectOption(devices[0]);
      await field('Hierarchy subsystem').selectOption(subsystem);
      const before = await snapshot(p);
      await dialog(p).getByRole('button', { name: 'Preview hierarchy edit', exact: true }).click();
      await until(async () => !!(await dialog(p).getByRole('alert').innerText()));
      assert.deepEqual((await snapshot(p)).revision, before.revision);
      await dialog(p).getByRole('button', { name: 'Cancel', exact: true }).click();
      await open(p);
      await field('Hierarchy operation').selectOption('move_device');
      await field('Hierarchy device').selectOption(id(0xe60404));
      await field('Hierarchy subsystem').selectOption(subsystem);
      await preview();
      await apply();
      await open(p);
      await field('Hierarchy operation').selectOption('port');
      await dialog(p)
        .getByRole('textbox', { name: 'Hierarchy name', exact: true })
        .fill('H-New interface');
      await field('Hierarchy subsystem').selectOption(subsystem);
      await field('Hierarchy terminal').selectOption(id(0xe60505));
      await preview();
      await apply();
      const saved = await save(p);
      const port = saved.ports.find((p) => p.name === 'H-New interface');
      assert.equal(port.terminal, id(0xe60505));
      assert.equal(port.subsystem, subsystem);
      assert.equal(saved.devices.find((d) => d.id === id(0xe60404)).subsystem, subsystem);
      assert.deepEqual(saved.drawing, seeded.drawing);
      assert.deepEqual(saved.hierarchy, seeded.hierarchy);
      assert.deepEqual(saved.conductors, seeded.conductors);
      assert.deepEqual(saved.cables, seeded.cables);
      await p.locator('.quick-access [data-action="document.undo"]').click();
      await until(async () => (await snapshot(p)).dirty);
      assert.equal(
        (await save(p)).ports.some((p) => p.id === port.id),
        false,
      );
      await p.locator('.quick-access [data-action="document.redo"]').click();
      await until(async () => (await snapshot(p)).dirty);
      assert.deepEqual(
        (await save(p)).ports.find((p) => p.id === port.id),
        port,
      );
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
  test('hierarchy breadcrumbs follow actual visits and reopen an explicitly closed source without altering the document', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    await replaceProject(seed());
    const p = await page();
    try {
      await show(p, 0);
      const before = await snapshot(p);
      await p.getByRole('button', { name: 'Open detail H-Conveyor', exact: true }).click();
      await until(async () => (await activeSheetId(p)) === sheets[1]);
      const trail = p.getByRole('navigation', { name: 'Hierarchy navigation trail', exact: true });
      await trail.getByRole('button', { name: 'H-1 · Hierarchy overview', exact: true }).waitFor();
      await p.getByRole('button', { name: 'Close H-1 · Hierarchy overview', exact: true }).click();
      await trail.getByRole('button', { name: 'H-1 · Hierarchy overview', exact: true }).click();
      await until(async () => (await activeSheetId(p)) === sheets[0]);
      assert.equal(
        await p.getByRole('tab', { name: 'H-1 · Hierarchy overview', exact: true }).count(),
        1,
      );
      assert.equal(
        await p.getByRole('button', { name: 'Back through hierarchy', exact: true }).isVisible(),
        false,
      );
      const after = await snapshot(p);
      for (const key of ['revision', 'dirty', 'scene']) assert.deepEqual(after[key], before[key]);
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
}
