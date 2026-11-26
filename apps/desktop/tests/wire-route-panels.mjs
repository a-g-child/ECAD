/** Real Rust-backed panel stages and geometry-only cancellation on narrow workspaces. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { resolve } from 'node:path';
import { menuCommand } from './command-surface.mjs';
async function footerVisible(panel) {
  const frame = await panel.boundingBox(),
    footer = await panel.locator('.placement-footer').boundingBox();
  assert.ok(footer.y >= frame.y && footer.y + footer.height <= frame.y + frame.height + 1);
  assert.equal(await panel.evaluate((n) => n.scrollWidth > n.clientWidth), false);
}
async function unchanged(p, before, snapshot) {
  const after = await snapshot(p);
  for (const key of ['revision', 'dirty', 'scene']) assert.deepEqual(after[key], before[key]);
}
export function registerWireRoutePanels({
  setup,
  page,
  baseline,
  begin,
  click,
  snapshot,
  until,
  project,
  replaceProject,
  root,
}) {
  test('wire guidance shows source validation, accepted bends and fixed actions without partial electrical edits', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const p = await setup();
    try {
      await p.setViewportSize({ width: 960, height: 640 });
      const before = await snapshot(p),
        canvas = await p.locator('.canvas').boundingBox();
      await begin(p);
      const panel = p.getByRole('toolbar', { name: 'Wire drawing', exact: true });
      assert.match(await panel.locator('.placement-stage').textContent(), /Choose start position/);
      assert.equal(await panel.locator('.placement-guidance').isVisible(), false);
      await click(p, 115, 65);
      await until(async () =>
        (await panel.locator('.placement-stage').textContent()).includes('Choose destination'),
      );
      assert.equal(await panel.locator('.placement-error').isVisible(), false);
      await click(p, 60, 30);
      await until(async () =>
        (await panel.locator('.placement-instruction').textContent()).includes('1 accepted bends'),
      );
      await panel.getByRole('button', { name: 'Back', exact: true }).click();
      await until(async () =>
        (await panel.locator('.placement-instruction').textContent()).includes('0 accepted bends'),
      );
      await unchanged(p, before, snapshot);
      await footerVisible(panel);
      assert.deepEqual(await p.locator('.canvas').boundingBox(), canvas);
      await p.screenshot({ path: resolve(root, 'target/ui/wire-guidance.png') });
      await panel.getByRole('button', { name: 'Cancel', exact: true }).click();
      await panel.waitFor({ state: 'hidden' });
      await until(
        async () => await p.getByRole('button', { name: 'Save project', exact: true }).isEnabled(),
      );
      await unchanged(p, before, snapshot);
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
  test('wire section removal previews a continuous path and supports exact undo', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const p = await setup();
    try {
      await p.getByRole('button', { name: 'Electrical explorer', exact: true }).click();
      const before = await snapshot(p);
      const route = before.scene.find(
        (row) => row.target.kind === 'route' && row.points.length >= 4,
      );
      assert.ok(route, 'Demo supplies an editable dogleg');
      await p.locator(`.tree-item[data-object="route:${route.target.id}"]`).click();
      await menuCommand(p, 'Edit', 'drawing.route.edit_segment');
      const panel = p.locator('.route-segment-bar');
      await panel.getByRole('combobox', { name: 'Wire segment', exact: true }).selectOption('1');
      await until(
        async () =>
          await panel.getByRole('button', { name: 'Collapse section', exact: true }).isEnabled(),
      );
      const originalSpan = p.locator('.route-segment-selection');
      assert.equal(await originalSpan.count(), 1);
      assert.equal(
        await originalSpan.evaluate((node) => getComputedStyle(node).strokeWidth),
        '1.5px',
      );
      await panel.getByRole('button', { name: 'Collapse section', exact: true }).click();
      await panel.waitFor({ state: 'hidden' });
      const after = await snapshot(p);
      const changed = after.scene.find(
        (row) => row.target.kind === 'route' && row.target.id === route.target.id,
      );
      assert.ok(changed.points.length < route.points.length);
      assert.deepEqual(changed.points[0], route.points[0]);
      assert.deepEqual(changed.points.at(-1), route.points.at(-1));
      for (let i = 1; i < changed.points.length; i++)
        assert.ok(
          changed.points[i][0] === changed.points[i - 1][0] ||
            changed.points[i][1] === changed.points[i - 1][1],
        );
      assert.deepEqual(after.objects, before.objects);
      await menuCommand(p, 'Edit', 'document.undo');
      await until(
        async () => JSON.stringify((await snapshot(p)).scene) === JSON.stringify(before.scene),
      );
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
  test('a second wire click isolates one section, deletes directly, undoes and opens exact editing', async () => {
    const p = await setup();
    try {
      const before = await snapshot(p);
      const route = before.scene.find(
        (row) => row.target.kind === 'route' && row.points.length >= 4,
      );
      assert.ok(route);
      // Fit the route into the available canvas without clicking through floating chrome.
      const { exposeDrawingPoints } = await import('./drawing-pointer.mjs');
      const middle = (i) => [
        (route.points[i][0] + route.points[i + 1][0]) / 2,
        (route.points[i][1] + route.points[i + 1][1]) / 2,
      ];
      const clickSection = async (i, scope) => {
        const point = middle(i);
        await exposeDrawingPoints(p, [point]);
        const screen = await p.locator('svg.drawing').evaluate((svg, [x, y]) => {
          const p = new DOMPoint(x, y).matrixTransform(svg.getScreenCTM());
          return { x: p.x, y: p.y };
        }, point);
        if (scope) {
          await p.mouse.move(screen.x, screen.y);
          const hint = p.locator('.wire-selection-hint');
          await hint.waitFor();
          assert.equal(await hint.innerText(), scope);
          const points =
            scope === 'Select whole wire' ? route.points : route.points.slice(i, i + 2);
          assert.equal(
            await p.locator('.route-preselection').getAttribute('points'),
            points.map((p) => p.join(',')).join(' '),
          );
          await unchanged(p, before, snapshot);
        }
        await p.mouse.click(screen.x, screen.y);
      };
      await p.locator('.canvas').focus();
      await p.keyboard.press('Escape');
      // Clear any inherited route selection before testing the first click.
      await p.getByRole('button', { name: 'Electrical explorer', exact: true }).click();
      const other = before.objects.find((row) => row.target.kind === 'conductor');
      await p.locator(`.tree-item[data-object="conductor:${other.target.id}"]`).click();
      await clickSection(1, 'Select whole wire');
      assert.equal(await p.locator('.route-section-selected').count(), 0);
      assert.equal(
        await p.locator(`g.selected[data-object="route:${route.target.id}"]`).count(),
        1,
      );
      const inspector = p.locator('[data-inspected-object="route:' + route.target.id + '"]');
      await inspector.locator('[data-property="route_anchor_a"]').waitFor();
      assert.equal(await inspector.locator('[data-property="identity"]').count(), 0);
      assert.equal(
        await inspector.locator('[data-property="route_anchor_a"] .property-value').innerText(),
        route.route_terminals[0],
      );
      assert.match(
        await inspector.locator('[data-property="drawing_view"] .property-value').innerText(),
        /Conveyor/,
      );
      const bend = p.locator('.route-handles [data-route-vertex="1"]');
      await exposeDrawingPoints(p, [route.points[1]]);
      await bend.hover();
      assert.equal(await p.locator('.wire-selection-hint').innerText(), 'Drag to move bend 1');
      await unchanged(p, before, snapshot);
      await clickSection(0);
      assert.equal(await p.locator('.route-cut-side').count(), 0);
      assert.ok(route.route_terminals[0]);
      await p
        .getByText(
          `Wire segment 1 selected · Cut exposes 1 free end · Detaches wire from ${route.route_terminals[0]} · Core stays in -C1`,
          { exact: true },
        )
        .waitFor();
      await clickSection(1, 'Select wire segment 2');
      const section = p.locator('.route-section-selected');
      await section.waitFor({ state: 'attached' });
      assert.equal(await section.getAttribute('data-route-segment'), '1');
      assert.equal(await p.locator('.route-cut-end').count(), 2);
      const sides = p.locator('.route-cut-side');
      assert.deepEqual(await sides.allTextContents(), ['A-side', 'B-side']);
      assert.deepEqual(
        await sides.evaluateAll((labels) =>
          labels.map((label) => ['x', 'y'].map((axis) => Number(label.getAttribute(axis)))),
        ),
        route.points.slice(1, 3),
      );
      await p
        .getByText(
          `Wire segment 2 selected · Cut exposes 2 free ends · A-side stays in -C1 · B-side (${route.route_terminals[1]}) becomes a standalone wire`,
          { exact: true },
        )
        .waitFor();
      await unchanged(p, before, snapshot);
      await p.keyboard.press('Delete');
      await until(
        async () =>
          JSON.stringify((await snapshot(p)).revision) !== JSON.stringify(before.revision),
      );
      assert.equal(
        await p.getByRole('dialog', { name: 'Delete wire section', exact: true }).isVisible(),
        false,
      );
      await p
        .locator('.status-message')
        .filter({ hasText: 'Wire section deleted · one undo operation' })
        .waitFor();
      await menuCommand(p, 'Edit', 'document.undo');
      await until(
        async () => JSON.stringify((await snapshot(p)).scene) === JSON.stringify(before.scene),
      );
      await until(
        async () => await p.getByRole('button', { name: 'Save project', exact: true }).isEnabled(),
      );
      const restored = await snapshot(p);
      await p.locator(`.tree-item[data-object="route:${route.target.id}"]`).click();
      await clickSection(2);
      assert.equal(await section.getAttribute('data-route-segment'), '2');
      await p.screenshot({ path: resolve(root, 'target/ui/route-section-selection.png') });
      await menuCommand(p, 'Edit', 'drawing.route.edit_segment');
      const panel = p.locator('.route-segment-bar');
      await panel.waitFor();
      const segment = panel.getByRole('combobox', { name: 'Wire segment', exact: true });
      await until(async () => (await segment.inputValue()) === '2');
      await panel.getByRole('button', { name: 'Cancel', exact: true }).click();
      await until(
        async () => await p.getByRole('button', { name: 'Save project', exact: true }).isEnabled(),
      );
      await clickSection(1);
      await section.waitFor({ state: 'attached' });
      await p.keyboard.press('Escape');
      await section.waitFor({ state: 'detached' });
      assert.equal(await p.locator('.route-cut-end').count(), 0);
      assert.equal(await p.locator('.route-cut-side').count(), 0);
      assert.equal(
        await p.locator(`g.selected[data-object="route:${route.target.id}"]`).count(),
        1,
      );
      await unchanged(p, restored, snapshot);
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
    }
  });
  test('Delete cuts the isolated wire section into floating pieces with one exact undo', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const fixture = structuredClone(baseline());
    const drawing = fixture.drawing;
    const source = drawing.routes[0];
    fixture.schema_version = Math.max(fixture.schema_version, 24);
    fixture.wire_numbers = (fixture.wire_numbers ?? []).filter(
      (w) => w.conductor !== source.conductor,
    );
    fixture.wire_numbers.push({ conductor: source.conductor, number: 'W-17' });
    const wire = fixture.conductors.find((w) => w.id === source.conductor);
    wire.physical = { ...wire.physical, core_mark: '002' };
    const junction = fixture.devices.find((d) => d.terminals.some((t) => t.id === wire.a));
    junction.kind = 'junction';
    fixture.conductors.push({ id: '0000000000000000000000000000f040', a: wire.a, b: null });
    const remaining =
      fixture.conductors.flatMap((w) => [w.a, w.b]).filter((t) => t === wire.a).length - 1;
    const view = '0000000000000000000000000000f010';
    const copy = '0000000000000000000000000000f020';
    drawing.views.push({
      ...drawing.views.find((v) => v.id === source.view),
      id: view,
      name: 'Cabinet detail',
    });
    const anchors = source.anchors.map((id, i) => {
      const anchor = {
        ...drawing.anchors.find((a) => a.id === id),
        id: (0xf030 + i).toString(16).padStart(32, '0'),
        view,
      };
      drawing.anchors.push(anchor);
      return anchor.id;
    });
    drawing.routes.push({ ...source, id: copy, view, anchors });
    await replaceProject(fixture);
    const p = await page({ electrical: false });
    try {
      const before = await snapshot(p);
      const route = before.scene.find(
        (row) => row.target.kind === 'route' && row.target.id === source.id,
      );
      assert.ok(route);
      await p.getByRole('button', { name: 'Electrical explorer', exact: true }).click();
      await p.locator(`.tree-item[data-object="route:${route.target.id}"]`).click();
      const index = Math.floor((route.points.length - 2) / 2);
      const { exposeDrawingPoints } = await import('./drawing-pointer.mjs');
      const clickLeg = async (i) => {
        const point = route.points[i].map((n, axis) => (n + route.points[i + 1][axis]) / 2);
        await exposeDrawingPoints(p, [point]);
        const screen = await p.locator('svg.drawing').evaluate((svg, [x, y]) => {
          const p = new DOMPoint(x, y).matrixTransform(svg.getScreenCTM());
          return { x: p.x, y: p.y };
        }, point);
        await p.mouse.click(screen.x, screen.y);
      };
      await clickLeg(0);
      const scope = p.getByLabel('Editor selection', { exact: true });
      assert.ok(
        (await scope.innerText()).includes(
          `${route.route_terminals[0]} will have ${remaining} connected wire end`,
        ),
      );
      await clickLeg(index);
      assert.equal(
        await p.locator('.route-section-selected').getAttribute('data-route-segment'),
        String(index),
      );
      assert.doesNotMatch(await scope.innerText(), /will have/);
      assert.match(await scope.innerText(), /Only A-side keeps wire number W-17 and core mark 002/);
      assert.match(await scope.innerText(), /Removes the entire wire path from Cabinet detail/);
      assert.equal(await scope.getAttribute('title'), await scope.innerText());
      await unchanged(p, before, snapshot);
      await p.keyboard.press('Delete');
      assert.equal(
        await p.getByRole('dialog', { name: 'Delete wire section', exact: true }).isVisible(),
        false,
      );
      await until(
        async () =>
          JSON.stringify((await snapshot(p)).revision) !== JSON.stringify(before.revision),
      );
      await p
        .locator('.status-message')
        .filter({ hasText: 'Wire section deleted · one undo operation' })
        .waitFor();
      const after = await snapshot(p);
      assert.ok(!after.scene.some((r) => r.target.kind === 'route' && r.target.id === copy));
      const originalIds = new Set(before.scene.map((row) => `${row.target.kind}:${row.target.id}`));
      const kept = after.scene.find(
        (row) => row.target.kind === 'route' && row.target.id === route.target.id,
      );
      const added = after.scene.find(
        (row) => row.target.kind === 'route' && !originalIds.has(`route:${row.target.id}`),
      );
      assert.equal(kept.route_wire_number, 'W-17');
      assert.equal(kept.route_core_mark, '002');
      assert.equal(added.route_wire_number, undefined);
      assert.equal(added.route_core_mark, undefined);
      assert.deepEqual(kept.points, route.points.slice(0, index + 1));
      assert.deepEqual(added.points, route.points.slice(index + 1));
      const wires = (snapshot) =>
        snapshot.objects.filter((row) => row.target.kind === 'conductor').length;
      assert.equal(wires(after), wires(before) + 1);
      await until(
        async () => await p.getByRole('button', { name: 'Save project', exact: true }).isEnabled(),
      );
      await menuCommand(p, 'Edit', 'document.undo');
      await until(
        async () => JSON.stringify((await snapshot(p)).scene) === JSON.stringify(before.scene),
      );
      await until(
        async () => await p.getByRole('button', { name: 'Save project', exact: true }).isEnabled(),
      );
      await menuCommand(p, 'Edit', 'document.redo');
      await until(
        async () => JSON.stringify((await snapshot(p)).scene) === JSON.stringify(after.scene),
      );
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
  test('route guidance keeps local numeric errors, native disclosure keys and explicit segment/vertex fields', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const p = await setup();
    try {
      await p.getByRole('button', { name: 'Electrical explorer', exact: true }).click();
      const before = await snapshot(p),
        route = before.scene.find((row) => row.target.kind === 'route');
      await p.locator(`.tree-item[data-object="route:${route.target.id}"]`).click();
      await p.setViewportSize({ width: 960, height: 640 });
      const canvas = await p.locator('.canvas').boundingBox();
      await menuCommand(p, 'Edit', 'drawing.route.edit_segment');
      const panel = p.getByRole('dialog', { name: 'Edit wire segment', exact: true });
      const coordinate = panel.getByRole('textbox', { name: /^Wire segment [XY] \(/ });
      await coordinate.waitFor();
      assert.equal(await panel.locator('.placement-stage').textContent(), 'Review segment');
      await coordinate.fill('invalid');
      await until(async () => await panel.locator('.placement-error').isVisible());
      assert.equal(await coordinate.inputValue(), 'invalid');
      const apply = panel.getByRole('button', { name: 'Apply', exact: true });
      assert.equal(await apply.isDisabled(), true);
      await panel.locator('summary').focus();
      await p.keyboard.press('Enter');
      assert.equal(await coordinate.isVisible(), false);
      await unchanged(p, before, snapshot);
      await p.keyboard.press('Space');
      await coordinate.fill('2000');
      await until(async () => await apply.isEnabled());
      await panel.getByRole('combobox', { name: 'Wire segment', exact: true }).selectOption('v:1');
      const y = panel.getByRole('textbox', { name: 'Wire vertex Y (µm)', exact: true });
      await y.waitFor();
      assert.equal(await panel.locator('.placement-stage').textContent(), 'Review interior vertex');
      await y.fill('invalid');
      await until(async () => await panel.locator('.placement-error').isVisible());
      assert.equal(await y.inputValue(), 'invalid');
      assert.equal(await apply.isDisabled(), true);
      await y.fill('3000');
      await until(async () => await apply.isEnabled());
      assert.equal(
        await p.locator('.status-message').evaluate((n) => n.classList.contains('error')),
        false,
      );
      await footerVisible(panel);
      assert.deepEqual(await p.locator('.canvas').boundingBox(), canvas);
      await p.screenshot({ path: resolve(root, 'target/ui/route-guidance.png') });
      await panel.getByRole('button', { name: 'Cancel', exact: true }).click();
      await panel.waitFor({ state: 'hidden' });
      await until(
        async () => await p.getByRole('button', { name: 'Save project', exact: true }).isEnabled(),
      );
      await unchanged(p, before, snapshot);
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
}
