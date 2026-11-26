/** Native-backed connector authoring, complete live labels and reviewed legacy geometry import. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
export function registerConnectionLabels({ page, until, project, replaceProject, baseline }) {
  const id = (n) => n.toString(16).padStart(32, '0');
  const device = id(0xea1001),
    definition = id(0xea2001),
    revision = id(0xea2002),
    label = id(0xea3001),
    wire = id(0xea4001);
  const terminals = Array.from({ length: 7 }, (_, i) => id(0xea5001 + i)),
    contacts = Array.from({ length: 7 }, (_, i) => id(0xea6001 + i));
  const dialog = (p) =>
    p.getByRole('dialog', { name: 'Connection labels and profiles', exact: true });
  const box = (p, name) => dialog(p).getByRole('combobox', { name, exact: true });
  const open = async (p) => {
    const menu = p
      .locator('.menubar .menu')
      .filter({ has: p.locator('summary', { hasText: /^Edit$/ }) });
    await menu.locator('summary').click();
    await menu
      .getByRole('button', { name: 'Connection labels and profiles…', exact: true })
      .click();
    await dialog(p).waitFor();
  };
  const preview = async (p) => {
    await dialog(p)
      .getByRole('button', { name: 'Preview connection label edit', exact: true })
      .click();
    await until(
      async () =>
        !(await dialog(p)
          .getByRole('button', { name: 'Apply connection label edit', exact: true })
          .isDisabled()),
    );
  };
  const apply = async (p) => {
    await preview(p);
    await dialog(p)
      .getByRole('button', { name: 'Apply connection label edit', exact: true })
      .click();
    await until(async () => !(await dialog(p).isVisible()));
  };
  const save = async (p) => {
    await p.getByRole('button', { name: 'Save project', exact: true }).click();
    await until(
      async () =>
        !(await p.getByRole('button', { name: 'Save project', exact: true }).isDisabled()),
    );
    return JSON.parse(await readFile(project(), 'utf8'));
  };
  const seed = () => {
    const p = structuredClone(baseline()),
      s = p.sheets.find((s) => s.kind === 'schematic' && s.placement);
    p.schema_version = 28;
    p.devices.push({
      id: device,
      designation: 'Live connector',
      subsystem: null,
      terminals: terminals.map((id, i) => ({ id, number: String(i + 1) })),
    });
    p.conductors.push(
      { id: wire, a: terminals[0], b: null },
      { id: id(0xea4002), a: terminals[0], b: terminals[1] },
    );
    const a = () => ({
      style: null,
      overrides: { font: null, text_height_um: null, stroke_width_um: null, colour: null },
    });
    p.connection_labels = {
      profiles: [
        {
          definition,
          revision,
          name: 'Live seven',
          source: 'Schematic test',
          reference_face: 'mating',
          contacts: contacts.map((id, i) => ({
            id,
            identifier: String(i + 1),
            position: [(i - 3) * 3000, 0],
            radius_um: 800,
            kind: 'generic',
          })),
          outlines: [],
          opposite: {
            positions: contacts.map((contact, i) => ({
              contact,
              position: [(3 - i) * 3000, 2000],
            })),
            outlines: [],
          },
        },
      ],
      labels: [
        {
          id: label,
          sheet: s.id,
          device,
          definition,
          revision,
          mapping: contacts.map((contact, i) => ({ contact, terminal: terminals[i] })),
          origin: [30000, 40000],
          face: 'reference',
          quarter_turns: 0,
          scale_percent: 100,
          composition: 'combined',
          appearance: a(),
          text_appearance: a(),
        },
      ],
    };
    return p;
  };
  test('Connection labels create a real seven-terminal device, local profile and explicit live mapping with exact undo and reopen', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const initial = structuredClone(baseline());
    initial.drawing.settings.text_creation.overrides.text_height_um = 1800;
    await replaceProject(initial);
    let p = await page();
    try {
      await open(p);
      await box(p, 'Connection label operation').selectOption('device');
      await dialog(p)
        .getByRole('textbox', { name: 'Connector designation', exact: true })
        .fill('Panel J7');
      await apply(p);
      await open(p);
      await box(p, 'Connection label operation').selectOption('profile');
      await dialog(p)
        .getByRole('textbox', { name: 'Profile name', exact: true })
        .fill('Panel seven');
      await apply(p);
      let stored = await save(p);
      const d = stored.devices.find((d) => d.designation === 'Panel J7'),
        profile = stored.connection_labels.profiles.find((p) => p.name === 'Panel seven');
      assert.equal(d.terminals.length, 7);
      await open(p);
      await box(p, 'Label device').selectOption(d.id);
      await box(p, 'Label profile').selectOption(`${profile.definition}:${profile.revision}`);
      await dialog(p)
        .getByRole('textbox', { name: /^Label X/ })
        .fill('30000');
      await dialog(p)
        .getByRole('textbox', { name: /^Label Y/ })
        .fill('40000');
      for (let n = 1; n <= 7; n++)
        await box(p, `Map contact ${n}`).selectOption(
          d.terminals.find((t) => t.number === String(n)).id,
        );
      await apply(p);
      await until(async () => (await p.locator('.canvas [data-connection-label]').count()) === 1);
      assert.equal(await p.locator('.canvas [data-connection-label] [data-contact]').count(), 7);
      stored = await save(p);
      const before = stored.connection_labels.labels[0];
      assert.equal(before.text_appearance.overrides.text_height_um, 1800);
      assert.equal(await p.locator('.canvas [data-identifier-overlap]').count(), 0);
      assert.equal(await p.locator('.canvas [data-template-overlap]').count(), 0);
      await p.screenshot({ path: '/tmp/ecad-connection-labels.png' });
      await p.locator('.canvas [data-connection-label]').press('Enter');
      await box(p, 'Label face').selectOption('opposite');
      await box(p, 'Face rotation').selectOption('1');
      await apply(p);
      const after = (await save(p)).connection_labels.labels[0];
      assert.equal(await p.locator('.canvas [data-identifier-overlap]').count(), 0);
      assert.deepEqual(after.mapping, before.mapping);
      assert.equal(after.quarter_turns, 1);
      await p.locator('.quick-access [data-action="document.undo"]').click();
      await until(async () =>
        (await p.locator('.canvas [data-connection-label]').textContent()).includes(
          'reference face',
        ),
      );
      assert.deepEqual((await save(p)).connection_labels.labels[0], before);
      await p.close();
      p = null;
      await replaceProject(stored);
      p = await page();
      assert.equal(await p.locator('.canvas [data-contact]').count(), 7);
      assert.deepEqual(p.errors, []);
    } finally {
      if (p) await p.close();
      await replaceProject(original);
    }
  });
  test('Connection labels refresh wire values, retain every row, protect edited previews and IME, copy geometry and show sheet overflow', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    await replaceProject(seed());
    const p = await page();
    try {
      const drawing = p.locator(`.canvas [data-connection-label="${label}"]`);
      await until(async () => (await drawing.count()) === 1);
      const originalOverflow = await drawing.getAttribute('data-overflow');
      assert.equal(await drawing.getAttribute('data-template-overlap'), 'true');
      assert.equal(await drawing.locator('[data-contact]').count(), 7);
      assert.ok((await drawing.textContent()).includes('Unconnected terminal'));
      await p.locator(`.tree button[data-object="conductor:${wire}"]`).click();
      const input = p.getByRole('textbox', { name: 'Wire number', exact: true });
      const longNumber = 'LIVE-007-' + '1234567890'.repeat(5);
      await input.fill(longNumber);
      await input.press('Enter');
      await until(async () => (await drawing.textContent()).includes('LIVE-007'));
      assert.ok((await drawing.textContent()).includes('Unnumbered'));
      assert.ok((await drawing.textContent()).includes(longNumber));
      await drawing.evaluate((n) =>
        n.dispatchEvent(
          new KeyboardEvent('keydown', { key: 'Enter', repeat: true, bubbles: true }),
        ),
      );
      assert.equal(await dialog(p).isVisible(), false);
      await drawing.press('Enter');
      await preview(p);
      const x = dialog(p).getByRole('textbox', { name: /^Label X/ });
      await x.fill('300000');
      assert.equal(
        await dialog(p)
          .getByRole('button', { name: 'Apply connection label edit', exact: true })
          .isDisabled(),
        true,
      );
      await x.evaluate((n) =>
        n.dispatchEvent(new CompositionEvent('compositionstart', { bubbles: true })),
      );
      assert.equal(
        await dialog(p)
          .getByRole('button', { name: 'Preview connection label edit', exact: true })
          .isDisabled(),
        true,
      );
      await x.evaluate((n) =>
        n.dispatchEvent(new CompositionEvent('compositionend', { bubbles: true })),
      );
      await apply(p);
      assert.equal(await drawing.getAttribute('data-overflow'), 'true');
      await p.locator('.quick-access [data-action="document.undo"]').click();
      await until(async () => (await drawing.getAttribute('data-overflow')) === originalOverflow);
      await open(p);
      await box(p, 'Connection label operation').selectOption('profile');
      await box(p, 'Copy connector profile').selectOption(`${definition}:${revision}`);
      await dialog(p)
        .getByRole('textbox', { name: 'Profile name', exact: true })
        .fill('Copied custom');
      await dialog(p)
        .getByRole('textbox', { name: /^Contact 1 X/ })
        .fill('-12000');
      await apply(p);
      const stored = await save(p);
      assert.equal(stored.connection_labels.profiles.length, 2);
      assert.equal(stored.connection_labels.labels[0].definition, definition);
      assert.equal(
        stored.connection_labels.profiles.find((p) => p.name === 'Copied custom').contacts[0]
          .position[0],
        -12000,
      );
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
  test('Connection labels review legacy geometry and unapplied assignments, reject unsupported imports and recover drafts after reload', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    await replaceProject(seed());
    const p = await page();
    try {
      await open(p);
      await box(p, 'Connection label operation').selectOption('import');
      const source = {
        document_version: 1,
        name: 'Legacy one',
        source: 'Schematic test',
        view: 'front',
        gender: 'male',
        next_id: 2,
        next_contact: 2,
        items: [
          {
            id: 1,
            kind: 'pin',
            x: 0,
            y: 0,
            angle: 0,
            number: '1',
            radius: 10,
            label: 'DO NOT APPLY',
            color: '#123456',
          },
        ],
        label_options: { pin_table: true },
      };
      await dialog(p)
        .getByRole('textbox', { name: 'Legacy document JSON', exact: true })
        .fill(JSON.stringify(source));
      await preview(p);
      assert.ok((await dialog(p).innerText()).includes('DO NOT APPLY'));
      assert.ok((await dialog(p).innerText()).includes('Unapplied legacy presentation'));
      await p.reload();
      await dialog(p).waitFor();
      assert.equal(
        await dialog(p)
          .getByRole('textbox', { name: 'Legacy document JSON', exact: true })
          .inputValue(),
        JSON.stringify(source),
      );
      assert.equal(
        await dialog(p)
          .getByRole('button', { name: 'Apply connection label edit', exact: true })
          .isDisabled(),
        true,
      );
      await apply(p);
      const stored = await save(p);
      assert.equal(stored.connection_labels.profiles.length, 2);
      assert.ok(!JSON.stringify(stored).includes('DO NOT APPLY'));
      assert.deepEqual(stored.connection_labels.labels, seed().connection_labels.labels);
      await open(p);
      await box(p, 'Connection label operation').selectOption('import');
      source.document_version = 2;
      await dialog(p)
        .getByRole('textbox', { name: 'Legacy document JSON', exact: true })
        .fill(JSON.stringify(source));
      await dialog(p)
        .getByRole('button', { name: 'Preview connection label edit', exact: true })
        .click();
      await until(
        async () => (await dialog(p).locator('.settings-error').last().innerText()).length > 0,
      );
      assert.equal(
        await dialog(p)
          .getByRole('button', { name: 'Apply connection label edit', exact: true })
          .isDisabled(),
        true,
      );
      await dialog(p).getByRole('button', { name: 'Cancel', exact: true }).click();
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
}
