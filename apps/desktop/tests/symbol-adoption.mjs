import { choosePlacementSymbol } from './symbol-fixture.mjs';
import { assertDialogPresentation } from './dialog-presentation.mjs';
/** Explicit saved revision adoption uses real equipment, routing, history and offline storage. */
import { test } from 'node:test';
import { clickCommand, commandControl } from './command-surface.mjs';
import assert from 'node:assert/strict';
import { readFile, writeFile, rm } from 'node:fs/promises';
import { dirname, resolve } from 'node:path';
export function registerSymbolAdoption({
  page,
  until,
  project,
  replaceProject,
  baseline,
  pressAction,
  root,
}) {
  test('Symbol revision review previews connected paths, validates replacement mappings and adopts exact saved bodies', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const libraryFile = resolve(dirname(project()), 'symbols.json');
    const oldLibrary = await readFile(libraryFile).catch(() => null);
    let p;
    try {
      await rm(libraryFile, { force: true });
      await replaceProject(structuredClone(baseline()));
      p = await page({ electrical: false });
      const snapshot = () =>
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
      const quick = (id) => p.locator(`.quick-access [data-action="document.${id}"]`);
      const click = async (x, y) => {
        const pt = await p.locator('.canvas svg.drawing').evaluate(
          (svg, [x, y]) => {
            const q = new DOMPoint(x, y).matrixTransform(svg.getScreenCTM());
            return { x: q.x, y: q.y };
          },
          [x, y],
        );
        await p.mouse.click(pt.x, pt.y);
      };
      await p.getByRole('tab', { name: 'Drawing', exact: true }).click();
      for (const [name, x] of [
        ['-ADOPT-A', '20000'],
        ['-ADOPT-B', '90000'],
      ]) {
        await p.getByRole('button', { name: 'Place symbol', exact: true }).click();
        await choosePlacementSymbol(p);
        const d = p.getByRole('dialog', { name: 'Place symbol', exact: true });
        await d.getByRole('textbox', { name: 'Designation', exact: true }).fill(name);
        await d.getByRole('textbox', { name: 'Origin X', exact: true }).fill(x);
        await d.getByRole('textbox', { name: 'Origin Y', exact: true }).fill('20000');
        await d.getByRole('button', { name: 'Place device', exact: true }).click();
        await d.waitFor({ state: 'hidden' });
        await until(async () => (await snapshot()).scene.some((r) => r.label === name));
      }
      await p.getByRole('button', { name: 'Draw wire', exact: true }).click();
      await p.locator('svg[data-wire-tool="connect"]').waitFor();
      await click(45, 25);
      await click(85, 25);
      await until(
        async () =>
          (await snapshot()).scene.filter((r) => r.target.kind === 'route').length >
          baseline().drawing.routes.length,
      );
      await pressAction(p, 'Save project');
      const saved = JSON.parse(await readFile(project(), 'utf8'));
      const oldBody = saved.symbols.revisions[0];
      const hex = (n) => n.toString(16).padStart(32, '0');
      const revised = structuredClone(oldBody);
      revised.reference.revision = hex(2002);
      revised.name = 'Revised connector';
      revised.pins.forEach((pin) => {
        pin.position_um[1] += 3000;
        pin.label = `R${pin.label}`;
      });
      const replacement = structuredClone(revised);
      replacement.reference.revision = hex(2003);
      replacement.name = 'Replacement pin connector';
      const firstPin = replacement.pins[0].id;
      replacement.pins[0].id = hex(2003);
      const incompatible = structuredClone(revised);
      incompatible.reference.revision = hex(2004);
      incompatible.name = 'Three pin connector';
      incompatible.pins.push({ id: hex(2004), label: 'Extra', position_um: [0, 0] });
      const library = {
        kind: 'ecad-symbol-library',
        schema_version: 1,
        categories: [],
        revisions: [oldBody, revised, replacement, incompatible].map((body, i) => ({
          number: i + 1,
          body,
        })),
        definitions: [
          {
            id: oldBody.reference.definition,
            category: null,
            description: '',
            tags: [],
            removed: false,
            recommended: revised.reference.revision,
          },
        ],
      };
      await writeFile(libraryFile, JSON.stringify(library));
      // The placement library is already open in memory. Pick up the external catalogue edit.
      await p.getByRole('tab', { name: 'Library', exact: true }).click();
      await p.getByRole('button', { name: 'Symbol library', exact: true }).click();
      const catalogue = p.getByRole('dialog', { name: 'Symbol library', exact: true });
      await catalogue.getByRole('button', { name: 'Reload library', exact: true }).click();
      await catalogue.getByRole('button', { name: 'Close library', exact: true }).click();
      await p.getByRole('tab', { name: 'Drawing', exact: true }).click();
      const before = await snapshot();
      const members = before.scene.filter(
        (r) => r.target.kind === 'symbol' && r.label.startsWith('-ADOPT'),
      );
      const select = async (both) => {
        await click(180, 120);
        await p
          .locator(`.canvas [data-object="symbol:${members[0].target.id}"] .symbol-bounds`)
          .click();
        if (both)
          await p
            .locator(`.canvas [data-object="symbol:${members[1].target.id}"] .symbol-bounds`)
            .click({ modifiers: ['Shift'] });
        await until(
          async () =>
            (await p.locator('.canvas [data-object^="symbol:"].selected').count()) ===
            (both ? 2 : 1),
        );
      };
      const review = async () => {
        const button = commandControl(p, 'Review symbol revision');
        await until(async () => !(await button.isDisabled()));
        await clickCommand(p, 'Review symbol revision');
        const d = p.getByRole('dialog', { name: 'Review symbol revision', exact: true });
        await d.waitFor();
        return d;
      };
      await select(true);
      let d = await review();
      const adopt = () => d.getByRole('button', { name: 'Adopt selected revision', exact: true });
      const target = () => d.getByRole('combobox', { name: 'Target symbol revision', exact: true });
      await until(async () => !(await adopt().isDisabled()));
      await p.setViewportSize({ width: 960, height: 640 });
      await assertDialogPresentation(p, d, 'Adopt selected revision');
      assert.match(await target().locator('option:checked').innerText(), /Revision 2.*Recommended/);
      assert.equal(await d.locator('fieldset').count(), 2);
      assert.match(await d.innerText(), /Moved/);
      await d.getByRole('img', { name: 'Proposed symbol and wire layout' }).waitFor();
      assert.deepEqual((await snapshot()).revision, before.revision);
      assert.deepEqual((await snapshot()).scene, before.scene);
      const option = async (name) =>
        target().selectOption(
          await target().locator('option').filter({ hasText: name }).getAttribute('value'),
        );
      await option('Three pin connector');
      await until(async () => (await d.innerText()).includes('3 pins, device has 2 terminals'));
      assert.equal(await adopt().isDisabled(), true);
      await assertDialogPresentation(p, d, 'Adopt selected revision');
      await option('Replacement pin connector');
      await until(async () =>
        (await d.innerText()).includes('Choose an existing terminal for every target pin'),
      );
      assert.equal(await adopt().isDisabled(), true);
      for (const member of members) {
        const mapping = saved.symbols.representations
          .find((r) => r.id === member.target.id)
          .pins.find((m) => m.pin === firstPin);
        await d
          .getByRole('combobox', {
            name: `Terminal for ${member.label} pin ${replacement.pins[0].label}`,
            exact: true,
          })
          .selectOption(mapping.terminal);
      }
      await until(async () => !(await adopt().isDisabled()));
      await p.setViewportSize({ width: 480, height: 640 });
      await assertDialogPresentation(p, d, 'Adopt selected revision');
      assert.equal(await d.locator('.symbol-revision-mappings select').count(), 4);
      assert.ok(
        (await d.getByRole('img', { name: 'Proposed symbol and wire layout' }).boundingBox())
          .height >= 240,
      );
      await p.setViewportSize({ width: 960, height: 640 });
      await d.getByRole('button', { name: 'Cancel', exact: true }).click();
      await d.waitFor({ state: 'hidden' });
      assert.deepEqual((await snapshot()).revision, before.revision);
      await select(true);
      d = await review();
      await until(async () => !(await adopt().isDisabled()));
      // Commit the captured exact body even if the external recommendation changes meanwhile.
      library.definitions[0].recommended = incompatible.reference.revision;
      await writeFile(libraryFile, JSON.stringify(library));
      await p.screenshot({ path: resolve(root, 'target/ui/symbol-revision-review.png') });
      await p.setViewportSize({ width: 1360, height: 880 });
      await adopt().click();
      await d.waitFor({ state: 'hidden' });
      await until(async () => !(await quick('save').isDisabled()));
      const after = await snapshot();
      const oldRoutes = before.scene.filter((r) => r.target.kind === 'route');
      const changed = after.scene
        .filter((r) => r.target.kind === 'route')
        .filter(
          (r) =>
            JSON.stringify(r.points) !==
            JSON.stringify(oldRoutes.find((old) => old.target.id === r.target.id)?.points),
        );
      assert.equal(changed.length, 1);
      const oldRoute = oldRoutes.find((r) => r.target.id === changed[0].target.id);
      assert.deepEqual(
        changed[0].points,
        oldRoute.points.map(([x, y]) => [x, y + 3]),
      );
      const equipment = (s) =>
        s.objects.filter((r) => ['device', 'terminal', 'conductor'].includes(r.target.kind));
      assert.deepEqual(equipment(after), equipment(before));
      await pressAction(p, 'Undo');
      assert.deepEqual((await snapshot()).scene, before.scene);
      await pressAction(p, 'Redo');
      assert.deepEqual((await snapshot()).scene, after.scene);
      await pressAction(p, 'Save project');
      const adopted = JSON.parse(await readFile(project(), 'utf8'));
      assert.equal(adopted.symbols.revisions.length, 2);
      assert.ok(
        adopted.symbols.representations.every(
          (r) => r.symbol.revision === revised.reference.revision,
        ),
      );
      assert.deepEqual(p.errors, []);
      await p.close();
      p = null;
      await rm(libraryFile, { force: true });
      await replaceProject(adopted);
      p = await page({ electrical: false });
      assert.deepEqual((await snapshot()).scene, after.scene);
      assert.deepEqual(p.errors, []);
    } finally {
      if (p) await p.close();
      if (oldLibrary) await writeFile(libraryFile, oldLibrary);
      else await rm(libraryFile, { force: true });
      await replaceProject(original);
    }
  });
}
