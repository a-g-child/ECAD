import { choosePlacementSymbol } from './symbol-fixture.mjs';
/** Repeated creation uses real closed proposals, fresh identities and independent undo steps. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { menuCommand } from './command-surface.mjs';
export function registerRepeatedPlacement({
  page,
  until,
  project,
  replaceProject,
  baseline,
  pressAction,
}) {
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
  const symbols = (s) => s.scene.filter((r) => r.target.kind === 'symbol');
  const devices = (s) => s.objects.filter((r) => r.target.kind === 'device');
  const ready = (p, scope = p) =>
    until(
      async () => !(await scope.getByRole('button', { name: 'Apply', exact: true }).isDisabled()),
    );
  async function openSymbol(p, existing = false) {
    await p.getByRole('tab', { name: 'Drawing', exact: true }).click();
    await p
      .getByRole('button', {
        name: existing ? 'Place existing device representation' : 'Place symbol',
        exact: true,
      })
      .click();
    if (!existing) await choosePlacementSymbol(p);
    const dialog = p.getByRole('dialog', {
      name: existing ? 'Place existing device representation' : 'Place symbol',
      exact: true,
    });
    await dialog.waitFor();
    return dialog;
  }
  test('repeated text retains literal content, previews a fresh identity and keeps each placement independently undoable', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    await replaceProject(structuredClone(baseline()));
    const p = await page();
    try {
      const before = await snapshot(p);
      await p.locator('.canvas').focus();
      await p.keyboard.press('t');
      const bar = p.locator('.single-placement-bar.annotation-bar');
      const text = bar.getByRole('textbox', { name: 'Annotation text', exact: true });
      await text.fill('Repeat Ω <literal>');
      await bar.getByRole('textbox', { name: 'Annotation X (µm)', exact: true }).fill('12000');
      await ready(p, bar);
      assert.equal(
        await text.evaluate((n) =>
          n.dispatchEvent(
            new KeyboardEvent('keydown', {
              key: 'Enter',
              repeat: true,
              bubbles: true,
              cancelable: true,
            }),
          ),
        ),
        true,
      );
      assert.equal(
        await text.evaluate((n) =>
          n.dispatchEvent(
            new KeyboardEvent('keydown', {
              key: 'Enter',
              ctrlKey: true,
              repeat: true,
              bubbles: true,
              cancelable: true,
            }),
          ),
        ),
        false,
      );
      const first = await p
        .locator('.move-preview[data-object^="label:"]')
        .first()
        .getAttribute('data-object');
      await bar.getByRole('button', { name: 'Place another', exact: true }).click();
      await ready(p, bar);
      assert.equal(await text.inputValue(), 'Repeat Ω <literal>');
      const second = await p
        .locator('.move-preview[data-object^="label:"]')
        .first()
        .getAttribute('data-object');
      assert.notEqual(first, second);
      const once = await snapshot(p);
      assert.equal(
        once.scene.filter((r) => r.target.kind === 'label').length,
        before.scene.filter((r) => r.target.kind === 'label').length + 1,
      );
      await bar.getByRole('textbox', { name: 'Annotation X (µm)', exact: true }).fill('36000');
      await ready(p, bar);
      await bar.getByRole('button', { name: 'Apply', exact: true }).click();
      await bar.waitFor({ state: 'hidden' });
      assert.equal(
        (await snapshot(p)).scene.filter((r) => r.target.kind === 'label').length,
        before.scene.filter((r) => r.target.kind === 'label').length + 2,
      );
      await pressAction(p, 'Undo', 'Undo complete');
      assert.deepEqual((await snapshot(p)).scene, once.scene);
      await pressAction(p, 'Undo', 'Undo complete');
      assert.deepEqual((await snapshot(p)).scene, before.scene);
      await p.locator('.canvas').focus();
      await p.keyboard.press('t');
      await text.fill('Cancel next');
      await ready(p, bar);
      await bar.getByRole('button', { name: 'Place another', exact: true }).click();
      await ready(p, bar);
      const committed = await snapshot(p);
      await text.press('Escape');
      await bar.waitFor({ state: 'hidden' });
      assert.deepEqual((await snapshot(p)).scene, committed.scene);
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
  test('repeated new symbols get fresh device terminals and available designations while representations keep explicit equipment', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    await replaceProject(structuredClone(baseline()));
    const p = await page();
    try {
      const before = await snapshot(p);
      let dialog = await openSymbol(p);
      await dialog.getByRole('textbox', { name: 'Designation', exact: true }).fill('-REP001');
      await dialog.getByRole('button', { name: 'Place another', exact: true }).click();
      const bar = p.locator('.single-placement-bar.symbol-bar');
      await ready(p, bar);
      const once = await snapshot(p);
      assert.equal(devices(once).length, devices(before).length + 1);
      assert.equal(
        await bar.getByRole('textbox', { name: 'Device designation', exact: true }).inputValue(),
        '-REP002',
      );
      await bar.getByRole('textbox', { name: 'Symbol X (µm)', exact: true }).fill('50000');
      await ready(p, bar);
      await bar.getByRole('button', { name: 'Apply', exact: true }).click();
      await bar.waitFor({ state: 'hidden' });
      const twice = await snapshot(p),
        created = devices(twice).filter(
          (d) => !devices(before).some((old) => old.target.id === d.target.id),
        );
      assert.equal(created.length, 2);
      assert.deepEqual(created.map((d) => d.label).sort(), ['-REP001', '-REP002']);
      const terminals = twice.objects.filter(
        (r) => r.target.kind === 'terminal' && created.some((d) => r.parent?.id === d.target.id),
      );
      assert.equal(new Set(terminals.map((t) => t.target.id)).size, terminals.length);
      assert.equal(symbols(twice).length, symbols(before).length + 2);
      await pressAction(p, 'Undo', 'Undo complete');
      assert.deepEqual((await snapshot(p)).scene, once.scene);
      const device = created.find((d) => d.label === '-REP001').target.id;
      dialog = await openSymbol(p, true);
      await dialog.getByRole('combobox', { name: 'Device', exact: true }).selectOption(device);
      await dialog.getByRole('button', { name: 'Place another', exact: true }).click();
      await ready(p, bar);
      assert.equal(
        (await bar
          .getByRole('textbox', { name: 'Device designation', exact: true })
          .getAttribute('readonly')) !== null,
        true,
      );
      await bar.getByRole('textbox', { name: 'Symbol X (µm)', exact: true }).fill('80000');
      await ready(p, bar);
      await bar.getByRole('button', { name: 'Apply', exact: true }).click();
      await bar.waitFor({ state: 'hidden' });
      const represented = await snapshot(p);
      assert.equal(devices(represented).length, devices(once).length);
      assert.equal(symbols(represented).filter((r) => r.symbol.device === device).length, 3);
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
  test('repeated connection labels keep explicit profile mappings and appearance while allocating new label and review identities', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    await replaceProject(structuredClone(baseline()));
    const p = await page();
    const dialog = p.getByRole('dialog', { name: 'Connection labels and profiles', exact: true });
    const open = async () => {
      await menuCommand(p, 'Edit', 'project.connection_labels.edit');
      await dialog.waitFor();
    };
    const preview = async () => {
      await dialog
        .getByRole('button', { name: 'Preview connection label edit', exact: true })
        .click();
      await until(
        async () =>
          !(await dialog
            .getByRole('button', { name: 'Apply connection label edit', exact: true })
            .isDisabled()),
      );
    };
    const apply = async () => {
      await preview();
      await dialog
        .getByRole('button', { name: 'Apply connection label edit', exact: true })
        .click();
      await dialog.waitFor({ state: 'hidden' });
    };
    try {
      await open();
      await dialog
        .getByRole('combobox', { name: 'Connection label operation', exact: true })
        .selectOption('device');
      await dialog
        .getByRole('textbox', { name: 'Connector designation', exact: true })
        .fill('Repeat connector');
      await apply();
      await open();
      await dialog
        .getByRole('combobox', { name: 'Connection label operation', exact: true })
        .selectOption('profile');
      await dialog
        .getByRole('textbox', { name: 'Profile name', exact: true })
        .fill('Repeat profile');
      await apply();
      const before = await snapshot(p),
        device = devices(before).find((d) => d.label === 'Repeat connector').target.id;
      await open();
      await dialog
        .getByRole('combobox', { name: 'Label device', exact: true })
        .selectOption(device);
      const terminal = before.objects.find(
        (r) => r.target.kind === 'terminal' && r.parent?.id === device,
      ).target.id;
      await dialog
        .getByRole('combobox', { name: 'Map contact 1', exact: true })
        .selectOption(terminal);
      await dialog.getByRole('textbox', { name: 'Label X (µm)', exact: true }).fill('11000');
      await preview();
      const requests = [];
      p.on('request', (r) => {
        if (r.url().endsWith('/bridge') && r.method() === 'POST') requests.push(r.postDataJSON());
      });
      await dialog.getByRole('button', { name: 'Place another', exact: true }).click();
      await until(
        async () =>
          (await dialog.isVisible()) &&
          !(await dialog
            .getByRole('button', { name: 'Preview connection label edit', exact: true })
            .isDisabled()),
      );
      assert.equal(
        await dialog.getByRole('combobox', { name: 'Label device', exact: true }).inputValue(),
        device,
      );
      assert.equal(
        await dialog.getByRole('combobox', { name: 'Map contact 1', exact: true }).inputValue(),
        terminal,
      );
      assert.equal(
        await dialog.getByRole('button', { name: 'Place another', exact: true }).isDisabled(),
        true,
      );
      const once = await snapshot(p);
      await dialog.getByRole('textbox', { name: 'Label X (µm)', exact: true }).fill('71000');
      await apply();
      const twice = await snapshot(p);
      assert.equal(twice.connection_labels.length, once.connection_labels.length + 1);
      assert.equal(devices(twice).length, devices(before).length);
      const previews = requests.filter(
        (r) => r.type === 'connection_labels' && r.request.operation === 'preview',
      );
      assert.ok(previews.length);
      const commits = requests.filter(
        (r) => r.type === 'connection_labels' && r.request.operation === 'commit',
      );
      assert.equal(commits.length, 2);
      assert.notEqual(commits[0].request.token, commits[1].request.token);
      await pressAction(p, 'Undo', 'Undo complete');
      assert.deepEqual((await snapshot(p)).connection_labels, once.connection_labels);
      await pressAction(p, 'Undo', 'Undo complete');
      assert.deepEqual((await snapshot(p)).connection_labels, before.connection_labels);
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
}
