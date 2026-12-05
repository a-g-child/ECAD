import { placeTestLabel } from './global-label-placement.mjs';
/** Single cable symbols and detailed pin symbols share actual connectors through real Rust state. */
import { registerSingleContactOverview } from './single-contact-overview.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { resolve } from 'node:path';
import { exposeDrawingPoints } from './drawing-pointer.mjs';
import { menuCommand } from './command-surface.mjs';
import { exerciseCableEditingParity } from './cable-editing-parity.mjs';
export function registerCableConnectors({ page, until, project, replaceProject, baseline, root }) {
  registerSingleContactOverview({ page, until, project, replaceProject, baseline });
  test('Cable connector symbols draw contextual cables and share detailed contacts', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    await replaceProject(structuredClone(baseline()));
    const p = await page({ electrical: false });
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
    const openChoice = async (name) => {
      await p.getByRole('tab', { name: 'Drawing', exact: true }).click();
      await p.getByRole('button', { name: 'Place symbol', exact: true }).click();
      const library = p.getByRole('dialog', { name: 'Symbol library', exact: true });
      await library.getByRole('button', { name: 'List view', exact: true }).click();
      await library
        .locator('[data-result-key^="builtin:"]')
        .filter({ hasText: name })
        .first()
        .click();
      await library.getByRole('button', { name: 'Place with options…', exact: true }).click();
      await library.waitFor({ state: 'hidden' });
      return p.getByRole('dialog', { name: 'Place symbol', exact: true });
    };
    const initialConductors = (await snapshot()).objects.filter(
      (r) => r.target.kind === 'conductor',
    ).length;
    const initialAnchors = (await snapshot()).scene.filter(
      (r) => r.target.kind === 'anchor',
    ).length;
    try {
      await p.getByRole('tab', { name: 'Library', exact: true }).click();
      await p
        .getByRole('tabpanel', { name: 'Library', exact: true })
        .getByRole('button', { name: 'Manufacturer parts library', exact: true })
        .click();
      const library = p.getByRole('main', { name: 'Manufacturer parts library', exact: true });
      await library.getByRole('button', { name: 'New manufacturer part', exact: true }).click();
      await library.getByLabel('Manufacturer', { exact: true }).fill('Cable connector test');
      await library.getByLabel('Order code', { exact: true }).fill('CABLE-EIGHT');
      await library.getByLabel('Number of connections', { exact: true }).fill('8');
      await library.getByRole('button', { name: 'Publish part revision', exact: true }).click();
      await until(() =>
        library.getByRole('button', { name: 'Assign to symbol', exact: true }).isEnabled(),
      );
      await library.getByRole('button', { name: 'Assign to symbol', exact: true }).click();
      const mapper = p.getByRole('region', { name: 'Symbol manufacturer mapping', exact: true });
      await mapper
        .getByLabel('Mapping symbol', { exact: true })
        .selectOption({ label: 'Cable connector (8 contacts) · Revision 1' });
      assert.equal(await mapper.getByLabel('Mapping mode', { exact: true }).isVisible(), false);
      await mapper.getByRole('button', { name: 'Apply part mapping', exact: true }).click();
      await until(async () => (await mapper.innerText()).includes('Mapping saved'));
      await mapper
        .getByRole('button', { name: 'Close symbol manufacturer mapping', exact: true })
        .click();
      await library
        .getByRole('button', { name: 'Close manufacturer parts library', exact: true })
        .click();
      // Library navigation remains available after the separate mapper closes.
      for (const [index, x] of [
        [1, '30 mm'],
        [2, '100 mm'],
      ]) {
        const dialog = await openChoice('Cable connector (8 contacts)');
        await dialog.getByLabel('Designation', { exact: true }).fill(`-CC${index}`);
        await dialog.getByLabel('Origin X', { exact: true }).fill(x);
        await dialog.getByLabel('Origin Y', { exact: true }).fill('30 mm');
        await dialog.getByRole('button', { name: 'Place device', exact: true }).click();
        await dialog.waitFor({ state: 'hidden' });
      }
      let s = await snapshot();
      assert.equal(s.connectors.length, 2);
      assert.equal(
        s.objects.filter((r) => r.target.kind === 'conductor').length,
        initialConductors,
      );
      assert.equal(s.scene.filter((r) => r.symbol?.cable_attachment).length, 2);
      assert.equal(s.scene.filter((r) => r.target.kind === 'anchor').length, initialAnchors);
      await p.getByRole('tab', { name: 'Electrical', exact: true }).click();
      const ports = s.scene
        .filter((r) => r.symbol?.cable_attachment)
        .sort((a, b) => a.label.localeCompare(b.label));
      const portPoint = async (id) => {
        const box = await p.locator(`[data-object="symbol:${id}"] .cable-attachment`).boundingBox();
        assert.ok(box);
        return [box.x + box.width / 2, box.y + box.height / 2];
      };
      const draw = async () => {
        await p.getByRole('button', { name: 'Draw wire', exact: true }).click();
        await p.locator('svg.drawing[data-wire-tool="connect"]').waitFor();
      };
      const start = await portPoint(ports[0].target.id),
        end = await portPoint(ports[1].target.id);
      await draw();
      await p.mouse.click(...start);
      await p.mouse.move(...end);
      await p.locator('.wire-connector-target[data-connection-kind="cable_connector"]').waitFor();
      assert.equal((await snapshot()).scene.filter((r) => r.cable_symbols).length, 0);
      await p.keyboard.press('Escape');
      await p.locator('svg.drawing[data-wire-tool]').waitFor({ state: 'detached' });
      assert.equal((await snapshot()).scene.filter((r) => r.cable_symbols).length, 0);
      await placeTestLabel(p, [65, 35], 'CABLE_BREAK');
      await draw();
      await p.mouse.click(...(await portPoint(ports[0].target.id)));
      await p.locator('[data-free-label]').click();
      await p.mouse.click(...(await portPoint(ports[1].target.id)));
      await p.locator('svg.drawing[data-wire-tool]').waitFor({ state: 'detached' });
      assert.equal((await snapshot()).global_labels[0].attachment.kind, 'cable');
      await p.locator('[data-global-label]').click();
      const tagProperties = p.getByRole('form', { name: 'Global label properties' });
      await tagProperties
        .getByRole('combobox', { name: 'Cable connection' })
        .selectOption({ index: 1 });
      await tagProperties.getByRole('button', { name: 'Apply', exact: true }).click();
      await until(async () => (await snapshot()).global_labels[0].attachment.kind === 'core');
      await menuCommand(p, 'Edit', 'document.undo');
      await until(async () => (await snapshot()).global_labels[0].attachment.kind === 'cable');

      await menuCommand(p, 'Edit', 'document.undo');
      await until(async () => (await snapshot()).global_labels[0]?.attachment.kind === 'free');
      await menuCommand(p, 'Edit', 'document.undo');
      await until(async () => (await snapshot()).global_labels.length === 0);
      await draw();
      await p.mouse.click(...start);
      await p.mouse.click(...end);
      await p.locator('svg.drawing[data-wire-tool]').waitFor({ state: 'detached' });
      let dialog;
      s = await snapshot();
      assert.equal(
        s.objects.filter((r) => r.target.kind === 'conductor').length,
        initialConductors + 8,
      );
      assert.equal(s.scene.filter((r) => r.cable_symbols).length, 1);
      await p
        .locator('.canvas [data-object^="cable:"] polyline.ink')
        .waitFor({ state: 'attached' });
      assert.equal(await p.locator('.canvas .cable-caption').textContent(), '-W1');
      // Cable paths use the same pointer and exact editing controls as individual wires.
      const cable = s.scene.find((r) => r.cable_symbols);
      const current = async () =>
        (await snapshot()).scene.find(
          (r) => r.target.kind === 'cable' && r.target.id === cable.target.id,
        ).points;
      const expectPoints = (points) =>
        until(async () => JSON.stringify(await current()) === JSON.stringify(points));
      const world = (point) =>
        p.locator('svg.drawing').evaluate((svg, point) => {
          const q = new DOMPoint(...point).matrixTransform(svg.getScreenCTM());
          return { x: q.x, y: q.y };
        }, point);
      const drag = async (from, to, cancel = false) => {
        await exposeDrawingPoints(p, [from, to]);
        const a = await world(from),
          b = await world(to);
        await p.mouse.move(a.x, a.y);
        await p.mouse.down();
        await p.mouse.move(b.x, b.y, { steps: 4 });
        if (cancel) {
          await until(async () => (await p.locator('.move-preview').count()) > 0);
          await p.keyboard.press('Escape');
        }
        await p.mouse.up();
      };
      await placeTestLabel(p, [65, 30], 'VIDEO', 'core');
      const [tag] = (await snapshot()).global_labels;
      assert.equal(tag.attachment.kind, 'core');
      assert.equal(tag.attachment.cable, cable.target.id);
      assert.ok(s.cable_cores[cable.target.id].some(([id]) => id === tag.attachment.conductor));
      await menuCommand(p, 'Edit', 'document.undo');
      await until(async () => (await snapshot()).global_labels.length === 0);
      await placeTestLabel(p, [65, 30], 'HARNESS', 'cable');
      const [reference] = (await snapshot()).global_labels;
      assert.equal(reference.attachment.kind, 'cable');
      assert.equal(reference.attachment.cable, cable.target.id);
      await menuCommand(p, 'Edit', 'document.undo');
      await until(async () => (await snapshot()).global_labels.length === 0);
      await drag([65, 30], [65, 45]);
      const lifted = [
        [30, 30],
        [30, 45],
        [100, 45],
        [100, 30],
      ];
      await expectPoints(lifted);
      assert.equal(await p.locator('.route-vertex-handle').count(), 2);
      await drag([30, 45], [40, 50]);
      await expectPoints([
        [30, 30],
        [30, 50],
        [100, 50],
        [100, 30],
      ]);
      const bent = await current();
      await menuCommand(p, 'Edit', 'document.undo');
      await expectPoints(lifted);
      await menuCommand(p, 'Edit', 'document.redo');
      await expectPoints(bent);
      await drag([70, 50], [70, 55], true);
      await expectPoints(bent);
      await until(
        async () =>
          await p.locator('.menubar [data-action="drawing.route.edit_segment"]').isEnabled(),
      );
      await menuCommand(p, 'Edit', 'drawing.route.edit_segment');
      const bar = p.locator('.route-segment-bar');
      await bar.getByRole('combobox', { name: 'Cable segment', exact: true }).selectOption('1');
      const coordinate = bar.locator('.move-coordinate:visible');
      await until(async () => (await coordinate.getAttribute('aria-label')).includes('Y'));
      await coordinate.fill('52.001 mm');
      await until(
        async () => await bar.getByRole('button', { name: 'Apply', exact: true }).isEnabled(),
      );
      await bar.getByRole('button', { name: 'Apply', exact: true }).click();
      await bar.waitFor({ state: 'hidden' });
      const exact = await current();
      assert.ok(exact.some(([, y]) => y === 52.001));
      await until(
        async () =>
          await p.locator('.menubar [data-action="drawing.route.edit_segment"]').isEnabled(),
      );
      await menuCommand(p, 'Edit', 'drawing.route.edit_segment');
      await bar.getByRole('combobox', { name: 'Cable segment', exact: true }).selectOption('1');
      await bar.getByRole('button', { name: 'Collapse section', exact: true }).click();
      await bar.waitFor({ state: 'hidden' });
      assert.ok((await current()).length < exact.length);
      await menuCommand(p, 'Edit', 'document.undo');
      await expectPoints(exact);
      assert.deepEqual((await snapshot()).objects, s.objects);
      assert.deepEqual(p.errors, []);
      await exerciseCableEditingParity({ p, snapshot, current, world, drag, until, cable });
      // A normal detailed library symbol of existing equipment adds drawing pins only.
      const source = await openChoice('Generic 8-pin connector');
      await source.getByRole('button', { name: 'Cancel', exact: true }).click();
      await p
        .getByRole('button', { name: 'Place existing device representation', exact: true })
        .click();
      const detail = p.getByRole('dialog', {
        name: 'Place existing device representation',
        exact: true,
      });
      await detail.waitFor();
      const detailOptions = await detail
        .getByLabel('Symbol body', { exact: true })
        .locator('option')
        .allTextContents();
      const detailLabel = detailOptions.find((n) => n.startsWith('Generic 8-pin connector'));
      assert.ok(detailLabel, JSON.stringify(detailOptions));
      await detail.getByLabel('Symbol body', { exact: true }).selectOption({ label: detailLabel });
      assert.equal(
        await detail
          .getByLabel('Symbol body', { exact: true })
          .locator('option:checked')
          .textContent(),
        detailLabel,
      );
      await detail.getByLabel('Device', { exact: true }).selectOption({ label: '-CC1' });
      await detail.getByLabel('Origin Y', { exact: true }).fill('80 mm');
      await detail.getByRole('button', { name: 'Place representation', exact: true }).click();
      await detail.waitFor({ state: 'hidden' });
      s = await snapshot();
      assert.equal(
        s.scene.filter((r) => r.target.kind === 'anchor').length,
        initialAnchors + 8,
        JSON.stringify(
          s.scene
            .filter((r) => r.symbol)
            .map((r) => ({
              label: r.label,
              source: r.symbol.source,
              attachment: r.symbol.cable_attachment,
            })),
        ),
      );
      assert.equal(s.connectors.length, 2);
      assert.equal(
        s.objects.filter((r) => r.target.kind === 'conductor').length,
        initialConductors + 8,
      );
      await p.screenshot({ path: resolve(root, 'target/ui/cable-connectors.png') });
      const simple = s.scene.find((r) => r.symbol?.cable_attachment);
      await p.locator(`[data-object="symbol:${simple.target.id}"] .symbol-bounds`).click();
      await p.getByRole('tab', { name: 'Electrical', exact: true }).click();
      await p.getByRole('button', { name: 'Manufacturer part mapping', exact: true }).click();
      dialog = p.getByRole('dialog', { name: 'Manufacturer part mapping', exact: true });
      await dialog.waitFor();
      assert.equal(await dialog.getByLabel('Mapping mode', { exact: true }).isVisible(), false);
      assert.match(
        await dialog
          .getByLabel('Manufacturer part', { exact: true })
          .locator('option:checked')
          .innerText(),
        /CABLE-EIGHT/,
      );
      await dialog.getByRole('button', { name: 'Cancel', exact: true }).click();
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
}
