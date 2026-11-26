import { automaticForm } from './automatic-form.mjs';
/** Real Rust-backed electrical revision adoption; fixture identities and maps are explicit. */
import { test } from 'node:test';
import { menuCommand } from './command-surface.mjs';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
export function registerSubsystemAdoption({ page, until, project, replaceProject, baseline }) {
  const id = (n) => n.toString(16).padStart(32, '0'),
    source = (n) => `${id(900)}@${id(n)}`;
  const ref = (n, rev) => ({ definition: id(n), revision: id(rev) });
  const body = (rev) => ({
    schema_version: 9,
    project_id: id(7000),
    subsystems: [{ id: id(10), name: 'Reusable test module', parent: null }],
    devices: [1, 2].map((n) => ({
      id: id(n),
      designation: `AD${n}`,
      subsystem: id(10),
      terminals: [{ id: id(n * 10 + 1), number: '1' }],
    })),
    ports: [{ id: id(1), subsystem: id(10), name: 'External signal', terminal: id(11) }],
    conductors: [1, 2].map((n) => ({
      id: id(n),
      a: n === 1 ? id(11) : null,
      b: n === 1 ? id(21) : null,
      physical: { nominal_area_um2: '750000', core_mark: `C${n}`, colours: ['blue'] },
    })),
    cables: [
      {
        id: id(1),
        designation: 'AD-CABLE',
        a: { kind: 'device', id: id(1) },
        b: { kind: 'device', id: id(2) },
        conductors: [id(1), id(2)],
      },
    ],
    manufacturer_parts: {
      sources: [
        {
          ...ref(700, rev),
          manufacturer: 'Fictional test maker',
          order_code: `DEVICE-${rev}`,
          description: 'Test declaration only',
          source: 'Local test source',
          kind: 'device',
          interface: null,
          terminals: [1, 2].map((n) => ({
            id: id(1000 + n),
            designation: `P${n}`,
            roles: ['signal'],
            max_voltage_mv: '24000',
            max_current_ma: '2000',
          })),
        },
      ],
      devices: [
        {
          device: id(1),
          kind: 'device',
          interface: null,
          requirements: [
            {
              terminal: id(11),
              role: 'signal',
              voltage_mv: '24000',
              current_ma: rev === 1 ? '1000' : '500',
            },
          ],
          assignment: {
            ...ref(700, rev),
            mapping: [
              { part_terminal: id(1001), terminal: id(11) },
              { part_terminal: id(1002), terminal: null },
            ],
            allow_unverified: false,
          },
        },
      ],
    },
    cable_parts: {
      sources: [
        {
          reference: ref(701, rev),
          manufacturer: 'Fictional cable maker',
          order_code: `CABLE-${rev}`,
          description: 'Test declaration only',
          source: 'Local cable source',
          cores: [1, 2].map((n) => ({
            id: id(2000 + n),
            designation: `K${n}`,
            roles: ['signal'],
            max_voltage_mv: '24000',
            max_current_ma: '2000',
            nominal_area_um2: '750000',
          })),
          construction: { pairs: [], screens: [] },
        },
      ],
      cables: [
        {
          cable: id(1),
          requirements: [1, 2].map((n) => ({
            conductor: id(n),
            role: 'signal',
            voltage_mv: '24000',
            current_ma: '1000',
          })),
          assignment: {
            reference: ref(701, rev),
            cores: [
              { part_core: id(2001), conductor: id(2) },
              { part_core: id(2002), conductor: id(1) },
            ],
            allow_unverified: false,
          },
        },
      ],
    },
  });
  const pair = (local, placed) => ({ local: id(local), placed: id(placed) });
  const seed = (local = false) => {
    const p = structuredClone(baseline());
    p.schema_version = 31;
    p.definitions = [1, 2, 3].map((n) => ({
      ...ref(900, n),
      root: id(10),
      body: body(n === 3 ? 1 : n),
    }));
    p.definitions[2].body.ports = [];
    p.manufacturer_parts = structuredClone(body(1).manufacturer_parts);
    p.manufacturer_parts.devices = [];
    p.cable_parts = structuredClone(body(1).cable_parts);
    p.cable_parts.cables = [];
    p.instances = [];
    p.local_origins = [];
    for (const offset of [10000, 20000]) {
      const placed = structuredClone(body(1));
      placed.subsystems.forEach((s) => {
        s.id = id(offset + 10);
        s.name = offset === 10000 ? 'Adoption Left' : 'Adoption Right';
      });
      placed.devices.forEach((d) => {
        d.id = id(offset + Number.parseInt(d.id, 16));
        d.subsystem = id(offset + 10);
        d.terminals.forEach((t) => (t.id = id(offset + Number.parseInt(t.id, 16))));
      });
      placed.ports.forEach((r) => {
        r.id = id(offset + 1);
        r.subsystem = id(offset + 10);
        r.terminal = id(offset + 11);
      });
      placed.conductors.forEach((c) => {
        c.id = id(offset + Number.parseInt(c.id, 16));
        if (c.a) c.a = id(offset + 11);
        if (c.b) c.b = id(offset + 21);
      });
      placed.cables.forEach((c) => {
        c.id = id(offset + 1);
        c.a.id = id(offset + 1);
        c.b.id = id(offset + 2);
        c.conductors = [id(offset + 1), id(offset + 2)];
      });
      const ds = placed.manufacturer_parts.devices[0];
      ds.device = id(offset + 1);
      ds.requirements[0].terminal = id(offset + 11);
      ds.assignment.mapping[0].terminal = id(offset + 11);
      const cs = placed.cable_parts.cables[0];
      cs.cable = id(offset + 1);
      cs.requirements.forEach((r, i) => (r.conductor = id(offset + i + 1)));
      cs.assignment.cores[0].conductor = id(offset + 2);
      cs.assignment.cores[1].conductor = id(offset + 1);
      p.manufacturer_parts.devices.push(ds);
      p.cable_parts.cables.push(cs);
      for (const k of ['subsystems', 'devices', 'ports', 'conductors', 'cables'])
        p[k].push(...placed[k]);
      const binding = {
        root: id(offset + 10),
        ...ref(900, 1),
        ids: {
          subsystems: [pair(10, offset + 10)],
          devices: [1, 2].map((n) => pair(n, offset + n)),
          terminals: [11, 21].map((n) => pair(n, offset + n)),
          ports: [pair(1, offset + 1)],
          conductors: [1, 2].map((n) => pair(n, offset + n)),
          cables: [pair(1, offset + 1)],
        },
      };
      (local && offset === 10000 ? p.local_origins : p.instances).push(binding);
    }
    p.conductors.push({ id: id(90000), a: id(10011), b: null });
    return p;
  };
  const dialog = (p) => p.getByRole('dialog', { name: 'Subsystem revision review', exact: true });
  const field = (p, n) => dialog(p).getByLabel(n, { exact: true });
  const button = (p, n) => dialog(p).getByRole('button', { name: n, exact: true });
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
  const open = async (p) => {
    const m = p
      .locator('.menubar .menu')
      .filter({ has: p.locator('summary', { hasText: /^Edit$/ }) });
    await m.locator('summary').click();
    await m.getByRole('button', { name: 'Review subsystem revision…', exact: true }).click();
    await dialog(p).waitFor();
    await field(p, 'Subsystem occurrence').selectOption(id(10010));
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
  test('Subsystem adoption reviews part-only changes and preserves other pins with exact history and offline reopening', async () => {
    const initial = seed();
    await replaceProject(initial);
    const p = await page();
    await open(p);
    assert.equal(await field(p, 'Target bundled revision').inputValue(), source(1));
    await automaticForm(dialog(p));
    assert.equal(await button(p, 'Apply subsystem update').isEnabled(), true);
    await field(p, 'Target bundled revision').selectOption(source(2));
    await preview(p);
    assert.equal(await button(p, 'Apply subsystem update').isEnabled(), true);
    assert.match(await dialog(p).textContent(), /Device requirements and mapping/);
    assert.match(await dialog(p).textContent(), /DEVICE-2/);
    assert.match(await dialog(p).textContent(), /CABLE-2/);
    assert.match(await dialog(p).textContent(), /Spare contact/);
    assert.match(await dialog(p).textContent(), /Checked declarations/);
    await button(p, 'Apply subsystem update').click();
    await dialog(p).waitFor({ state: 'hidden' });
    const saved = await save(p);
    assert.equal(saved.instances.find((r) => r.root === id(10010)).revision, id(2));
    assert.equal(saved.instances.find((r) => r.root === id(20010)).revision, id(1));
    for (const k of ['conductors', 'cables', 'devices', 'ports'])
      assert.deepEqual(saved[k], initial[k]);
    await p.getByRole('button', { name: 'Undo', exact: true }).click();
    const undone = await save(p);
    assert.deepEqual(undone.instances, initial.instances);
    assert.deepEqual(undone.manufacturer_parts, initial.manufacturer_parts);
    assert.deepEqual(undone.cable_parts, initial.cable_parts);
    await p.getByRole('button', { name: 'Redo', exact: true }).click();
    assert.deepEqual(await save(p), saved);
    await p.close();
    await replaceProject(saved);
    const reopened = await page();
    await open(reopened);
    assert.equal(await field(reopened, 'Target bundled revision').inputValue(), source(2));
    await button(reopened, 'Cancel').click();
    await reopened.close();
  });
  test('Subsystem adoption retains draft choices, protects composition and blocks external interface conflicts', async () => {
    await replaceProject(seed());
    let p = await page();
    await open(p);
    await field(p, 'Target bundled revision').selectOption(source(2));
    await until(async () => (await observed(p)).subsystem_adoption?.draft?.target === source(2));
    await p.reload();
    await dialog(p).waitFor();
    assert.equal(await field(p, 'Target bundled revision').inputValue(), source(2));
    await automaticForm(dialog(p));
    assert.equal(await button(p, 'Apply subsystem update').isEnabled(), true);
    await field(p, 'Target bundled revision').dispatchEvent('compositionstart');
    assert.equal(await button(p, 'Apply subsystem update').isDisabled(), true);
    await field(p, 'Target bundled revision').press('Escape');
    assert.equal(await dialog(p).isVisible(), true);
    await field(p, 'Target bundled revision').dispatchEvent('compositionend');
    await preview(p);
    assert.equal(await button(p, 'Apply subsystem update').isEnabled(), true);
    await field(p, 'Target bundled revision').selectOption(source(3));
    await automaticForm(dialog(p));
    assert.equal(await button(p, 'Apply subsystem update').isDisabled(), true);
    await preview(p);
    assert.equal(await button(p, 'Apply subsystem update').isDisabled(), true);
    assert.match(await dialog(p).textContent(), /Removed · Interface/);
    assert.notEqual(await dialog(p).getByRole('alert').textContent(), '');
    await button(p, 'Cancel').click();
    const saved = await save(p);
    assert.equal(saved.instances.find((r) => r.root === id(10010)).revision, id(1));
    await p.close();
  });
  test('Subsystem adoption labels local ancestry and leaves local variants read-only', async () => {
    await replaceProject(seed(true));
    const p = await page();
    await open(p);
    assert.equal(await field(p, 'Target bundled revision').isDisabled(), true);
    assert.equal(await button(p, 'Apply subsystem update').isDisabled(), true);
    assert.match(await dialog(p).textContent(), /historical ancestry/);
    await field(p, 'Subsystem occurrence').selectOption(id(20010));
    await field(p, 'Target bundled revision').selectOption(source(2));
    await preview(p);
    assert.equal(await button(p, 'Apply subsystem update').isEnabled(), true);
    await button(p, 'Cancel').click();
    await p.close();
  });
  test('ownership actions make one occurrence local without confirmation, retain ancestry and undo exact states', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const initial = seed();
    await replaceProject(initial);
    const p = await page();
    try {
      const root = p.locator(`.tree-item[data-object="subsystem:${id(10010)}"]`);
      await root.click();
      await until(async () =>
        (await p.locator('[data-property="source_ancestry"]').textContent()).includes(
          'Pinned occurrence',
        ),
      );
      await p.getByRole('button', { name: 'Make local', exact: true }).last().click();
      await until(async () =>
        (await p.locator('[data-property="source_ancestry"]').textContent()).includes(
          'historical source',
        ),
      );
      assert.equal(await p.getByRole('dialog', { name: 'Make local', exact: true }).count(), 0);
      const local = await save(p);
      assert.equal(local.instances.length, initial.instances.length - 1);
      assert.deepEqual(
        local.local_origins.find((b) => b.root === id(10010)),
        initial.instances.find((b) => b.root === id(10010)),
      );
      for (const key of ['devices', 'conductors', 'cables', 'definitions', 'views'])
        assert.deepEqual(local[key], initial[key]);
      await until(async () =>
        (await p.locator('[data-property="source_ancestry"]').textContent()).includes(
          'historical source',
        ),
      );
      await p.getByRole('button', { name: 'Forget ancestry', exact: true }).last().click();
      await until(
        async () => await p.getByRole('button', { name: 'Save project', exact: true }).isEnabled(),
      );
      assert.equal(
        (await save(p)).local_origins.some((b) => b.root === id(10010)),
        false,
      );
      await p.getByRole('button', { name: 'Undo', exact: true }).first().click();
      assert.deepEqual((await save(p)).local_origins, local.local_origins);
      await p.getByRole('button', { name: 'Undo', exact: true }).first().click();
      assert.deepEqual((await save(p)).instances, initial.instances);
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
  test('ownership entry points preserve pending fields and distinguish locked electrical fields from drawing scope', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    await replaceProject(seed());
    const p = await page();
    try {
      await p.locator(`.tree-item[data-object="subsystem:${id(10010)}"]`).click();
      const name = p.getByRole('textbox', { name: 'Name', exact: true });
      await name.fill('UNFINISHED');
      assert.equal(
        await p.getByRole('button', { name: 'Make local', exact: true }).last().isDisabled(),
        true,
      );
      assert.equal(await name.inputValue(), 'UNFINISHED');
      await name.press('Escape');
      await p.locator(`.tree-item[data-object="conductor:${id(10001)}"]`).click();
      await until(async () =>
        (await p.locator('[data-property="physical_colours"]').textContent()).includes(
          'Electrical object',
        ),
      );
      assert.equal(
        await p.getByRole('textbox', { name: 'Wire number', exact: true }).isEnabled(),
        true,
      );
      assert.match(
        await p.locator('[data-property="physical_colours"] .property-value').getAttribute('title'),
        /Pinned occurrence.*source/,
      );
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
  test('device BOM counts actual equipment, exports exact revisions and guards stale and pending inspection', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8')),
      initial = seed();
    await replaceProject(initial);
    const p = await page();
    try {
      const before = (await observed(p)).snapshot;
      await menuCommand(p, 'Reports', 'reports.bom.devices');
      const panel = p.locator('.report-pane[data-report="bom"]');
      await panel.waitFor();
      assert.equal(await panel.locator('[data-bom-object]').count(), initial.devices.length);
      assert.match(await panel.textContent(), /Unassigned/);
      assert.deepEqual((await observed(p)).snapshot.revision, before.revision);
      await panel.getByText(/^Quantities by exact part revision/).click();
      const quantities = panel.getByRole('table', {
        name: 'Quantities by exact part revision',
        exact: true,
      });
      assert.match(await quantities.textContent(), /DEVICE-1/);
      assert.match(await quantities.textContent(), new RegExp(id(700)));
      const download = p.waitForEvent('download');
      await panel.getByRole('button', { name: 'Export BOM CSV', exact: true }).click();
      const file = await download;
      assert.equal(file.suggestedFilename(), 'device-bom.csv');
      assert.match(await readFile(await file.path(), 'utf8'), /device_id.*part_revision/);
      await p.locator(`.tree-item[data-object="conductor:${id(1)}"]`).click();
      const field = p.getByRole('textbox', { name: 'Wire number', exact: true });
      await field.fill('BOM-PENDING');
      assert.equal(
        await panel.getByRole('button', { name: 'Export BOM CSV', exact: true }).isDisabled(),
        true,
      );
      assert.equal(await field.inputValue(), 'BOM-PENDING');
      await field.press('Enter');
      await until(async () => (await panel.textContent()).includes('The document changed'));
      assert.equal(
        await panel.getByRole('button', { name: 'Export BOM CSV', exact: true }).isDisabled(),
        true,
      );
      await panel.getByRole('button', { name: 'Refresh BOM', exact: true }).click();
      await until(
        async () =>
          !(await panel.getByRole('button', { name: 'Export BOM CSV', exact: true }).isDisabled()),
      );
      await panel
        .locator(`[data-bom-object="device:${id(10001)}"]`)
        .getByRole('button', { name: 'Inspect', exact: true })
        .click();
      await until(
        async () =>
          (await p.locator('.tree-item.selected').getAttribute('data-object')) ===
          `device:${id(10001)}`,
      );
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
  test('cable BOM retains empty assemblies and free cores and downloads the current detailed mapping', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8')),
      initial = seed();
    initial.cables.push({
      id: id(99001),
      designation: 'BOM EMPTY',
      a: { kind: 'device', id: initial.devices[0].id },
      b: { kind: 'device', id: initial.devices[0].id },
      conductors: [],
    });
    await replaceProject(initial);
    const p = await page();
    try {
      const before = (await observed(p)).snapshot;
      await menuCommand(p, 'Reports', 'reports.bom.cables');
      const panel = p.locator('.report-pane[data-report="bom"]');
      await panel.waitFor();
      assert.equal(await panel.locator('[data-bom-object]').count(), initial.cables.length);
      assert.match(await panel.textContent(), /BOM EMPTY/);
      await panel
        .locator(`[data-bom-object="cable:${id(10001)}"]`)
        .locator('summary')
        .click();
      assert.match(await panel.textContent(), /Free end/);
      const download = p.waitForEvent('download');
      await panel.getByRole('button', { name: 'Export core mapping CSV', exact: true }).click();
      const file = await download;
      assert.equal(file.suggestedFilename(), 'cable-core-mapping.csv');
      const csv = await readFile(await file.path(), 'utf8');
      assert.match(csv, /part_core_id/);
      assert.match(csv, /BOM EMPTY/);
      assert.deepEqual((await observed(p)).snapshot.revision, before.revision);
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
}
