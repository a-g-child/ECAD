import { registerMultiWireNudge } from './multi-wire-nudge.mjs';
import { menuCommand } from './command-surface.mjs';
import { choosePlacementSymbol } from './symbol-fixture.mjs';
import { registerWireJoins } from './wire-joins.mjs';
import { registerFloatingWires } from './floating-wires.mjs';
import { registerWireRoutePanels } from './wire-route-panels.mjs';
import { exposeDrawingPoints } from './drawing-pointer.mjs';
import { registerTerminationReview } from './termination-review.mjs';
/** Real connections and drawing-only deletion, including ordered clicks and electrical ownership. */
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { resolve } from 'node:path';
export function registerWireAuthoring({ page, until, project, replaceProject, baseline, root }) {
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
  const routes = (s) => s.scene.filter((r) => r.target.kind === 'route');
  const equipment = (s) =>
    s.objects.filter((r) => ['device', 'terminal', 'conductor'].includes(r.target.kind));
  const world = (p, x, y) =>
    p.locator('.canvas svg.drawing').evaluate(
      (svg, [x, y]) => {
        const q = new DOMPoint(x, y).matrixTransform(svg.getScreenCTM());
        return { x: q.x, y: q.y };
      },
      [x, y],
    );
  const click = async (p, x, y) => {
    const pt = await world(p, x, y);
    await p.mouse.click(pt.x, pt.y);
  };
  const undo = (p) => p.locator('.quick-access [data-action="document.undo"]').click();
  const redo = (p) => p.locator('.quick-access [data-action="document.redo"]').click();
  async function setup(straight = false) {
    await replaceProject(structuredClone(baseline()));
    const p = await page({ electrical: false });
    await p.getByRole('tab', { name: 'Drawing', exact: true }).click();
    for (const [name, x, y] of [
      ['-UI-WIRE-A', '20000', '20000'],
      ['-UI-WIRE-B', '90000', straight ? '20000' : '40000'],
    ]) {
      await p.getByRole('button', { name: 'Place symbol', exact: true }).click();
      await choosePlacementSymbol(p);
      const dialog = p.getByRole('dialog', { name: 'Place symbol', exact: true });
      await dialog.getByRole('textbox', { name: 'Designation', exact: true }).fill(name);
      await dialog.getByRole('textbox', { name: 'Origin X', exact: true }).fill(x);
      await dialog.getByRole('textbox', { name: 'Origin Y', exact: true }).fill(y);
      await dialog.getByRole('button', { name: 'Place device', exact: true }).click();
      await until(async () => (await snapshot(p)).scene.some((r) => r.label === name));
    }
    return p;
  }
  async function begin(p) {
    await p.getByRole('button', { name: 'Draw wire', exact: true }).click();
    await p.locator('svg[data-wire-tool="connect"]').waitFor();
    await exposeDrawingPoints(p, [
      [40, 20],
      [115, 65],
    ]);
  }
  registerMultiWireNudge({
    page,
    setup,
    snapshot,
    until,
    project,
    replaceProject,
    world,
    undo,
    redo,
    root,
  });
  test('Wire connects real symbol pins with accepted bends, preserves final clicks and reviews existing conductors', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const p = await setup();
    const before = await snapshot(p);
    const old = new Set(routes(before).map((r) => r.target.id));
    await begin(p);
    let delayed = false;
    await p.route('**/bridge', async (route) => {
      const request = route.request().postDataJSON();
      if (request?.type === 'wire' && request.request.operation === 'preview' && !delayed) {
        delayed = true;
        await new Promise((r) => setTimeout(r, 250));
      }
      await route.continue();
    });
    // Accepted rapid clicks remain ordered while source/hover validation is still in flight.
    await click(p, 45, 25);
    await click(p, 60.4, 30.2);
    await p.keyboard.down('Alt');
    await click(p, 85, 45);
    await p.keyboard.up('Alt');
    await until(async () => routes(await snapshot(p)).some((r) => !old.has(r.target.id)));
    await p.unroute('**/bridge');
    assert.equal(delayed, true);
    const after = await snapshot(p);
    const wire = routes(after).find((r) => !old.has(r.target.id));
    assert.deepEqual(wire.points[0], [45, 25]);
    assert.deepEqual(wire.points.at(-1), [85, 45]);
    assert.ok(wire.points.some(([x, y]) => x === 60 && y === 30));
    assert.ok(
      wire.points.slice(1).every(([x, y], i) => x === wire.points[i][0] || y === wire.points[i][1]),
    );
    assert.equal(
      equipment(after).filter((r) => r.target.kind === 'conductor').length,
      equipment(before).filter((r) => r.target.kind === 'conductor').length + 1,
    );
    await undo(p);
    await until(async () => routes(await snapshot(p)).length === routes(before).length);
    assert.deepEqual(equipment(await snapshot(p)), equipment(before));
    await redo(p);
    await until(async () => routes(await snapshot(p)).some((r) => r.target.id === wire.target.id));
    assert.deepEqual(
      routes(await snapshot(p)).find((r) => r.target.id === wire.target.id),
      wire,
    );
    const sourceSymbol = (await snapshot(p)).scene.find(
      (r) => r.shape === 'symbol' && r.label === '-UI-WIRE-A',
    );
    await p
      .locator(`.canvas [data-object="symbol:${sourceSymbol.target.id}"] .symbol-bounds`)
      .click();
    await p.keyboard.press('m');
    await p.getByRole('textbox', { name: /^Move X/ }).fill('30000');
    await p.getByRole('textbox', { name: /^Move Y/ }).fill('30000');
    const apply = p.locator('.move-bar').getByRole('button', { name: 'Apply', exact: true });
    await until(async () => !(await apply.isDisabled()));
    await apply.click();
    await until(
      async () =>
        JSON.stringify(
          (await snapshot(p)).scene.find((r) => r.target.id === sourceSymbol.target.id).points,
        ) === '[[30,30]]',
    );
    assert.deepEqual(
      routes(await snapshot(p)).find((r) => r.target.id === wire.target.id).points[0],
      [55, 35],
    );
    assert.deepEqual(
      routes(await snapshot(p))
        .find((r) => r.target.id === wire.target.id)
        .points.at(-1),
      [85, 45],
    );
    await undo(p);
    await until(
      async () =>
        JSON.stringify(
          routes(await snapshot(p)).find((r) => r.target.id === wire.target.id).points,
        ) === JSON.stringify(wire.points),
    );
    // An existing connection requires an explicit choice; selecting its existing route makes no edit.
    const connected = await snapshot(p);
    await begin(p);
    await click(p, 45, 25);
    await until(
      async () =>
        !(await p
          .locator('.wire-bar')
          .getByRole('button', { name: 'Flip bend', exact: true })
          .isDisabled()),
    );
    const destination = await world(p, 85, 45);
    await p.mouse.move(destination.x, destination.y);
    await until(
      async () =>
        await p
          .locator('.canvas .move-preview[data-object^="route:"] .ink')
          .evaluateAll((nodes) =>
            nodes.some((node) => node.getAttribute('points')?.endsWith('85,45')),
          ),
    );
    const hit = await p.evaluate(
      ({ x, y }) =>
        document.elementFromPoint(x, y)?.closest('[data-object]')?.getAttribute('data-object'),
      destination,
    );
    assert.ok(hit?.startsWith('anchor:'), `wire preview intercepted destination pin: ${hit}`);
    await p.mouse.click(destination.x, destination.y);
    const choices = p.getByRole('combobox', { name: 'Connection choice', exact: true });
    await choices.waitFor();
    assert.match(await p.locator('.wire-bar .placement-stage').textContent(), /Choose connection/);
    assert.equal(await p.locator('.wire-bar .placement-error').isVisible(), false);
    assert.deepEqual((await snapshot(p)).revision, connected.revision);
    assert.equal(
      await p
        .locator('.wire-bar')
        .getByRole('button', { name: 'Finish', exact: true })
        .isDisabled(),
      true,
    );
    const existing = await choices
      .locator('option')
      .evaluateAll((options) => options.find((o) => o.value && o.value !== 'new').value);
    await choices.selectOption(existing);
    const finish = p.locator('.wire-bar').getByRole('button', { name: 'Finish', exact: true });
    await until(async () => !(await finish.isDisabled()));
    await finish.click();
    await until(async () => (await p.locator('svg[data-wire-tool]').count()) === 0);
    assert.deepEqual((await snapshot(p)).revision, connected.revision);
    assert.equal(await p.locator(`[data-object="route:${wire.target.id}"].selected`).count(), 1);
    // Cancelled bends leave redo intact and create no partial conductors.
    await undo(p);
    await until(async () => routes(await snapshot(p)).length === routes(before).length);
    const undone = await snapshot(p);
    await begin(p);
    await click(p, 45, 25);
    await click(p, 65, 40);
    await p.keyboard.press('Escape');
    await until(async () => (await p.locator('svg[data-wire-tool]').count()) === 0);
    assert.deepEqual((await snapshot(p)).revision, undone.revision);
    await redo(p);
    await until(async () => routes(await snapshot(p)).some((r) => r.target.id === wire.target.id));
    await p.screenshot({ path: resolve(root, 'target/ui/connected-symbols.png') });
    await p.locator('.quick-access [data-action="document.save"]').click();
    await until(async () => !(await snapshot(p)).dirty);
    const saved = JSON.parse(await readFile(project(), 'utf8'));
    assert.deepEqual(p.errors, []);
    await p.close();
    await replaceProject(saved);
    const reopened = await page({ electrical: false });
    assert.deepEqual(
      routes(await snapshot(reopened)).find((r) => r.target.id === wire.target.id),
      wire,
    );
    assert.deepEqual(reopened.errors, []);
    await reopened.close();
    await replaceProject(original);
  });
  test('Delete and Backspace remove project objects from the drawing and tree with exact undo while text stays protected', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const p = await setup();
    const routeCount = routes(await snapshot(p)).length;
    await begin(p);
    await click(p, 45, 25);
    await click(p, 85, 45);
    await until(async () => routes(await snapshot(p)).length > routeCount);
    const connected = await snapshot(p);
    const symbol = connected.scene.find((r) => r.label === '-UI-WIRE-A' && r.shape === 'symbol');
    const body = p.locator(`.canvas [data-object="symbol:${symbol.target.id}"] .symbol-bounds`);
    await body.click();
    const designation = p.getByRole('textbox', { name: 'Designation', exact: true });
    await designation.waitFor();
    await designation.focus();
    await p.keyboard.press('Delete');
    assert.deepEqual((await snapshot(p)).revision, connected.revision);
    await p.keyboard.press('Escape');
    await p.locator('.canvas').focus();
    await p.keyboard.press('Delete');
    await until(
      async () => !(await snapshot(p)).scene.some((r) => r.target.id === symbol.target.id),
    );
    const removed = await snapshot(p);
    const device = connected.objects.find(
      (r) => r.target.kind === 'device' && r.label === '-UI-WIRE-A',
    );
    assert.ok(device);
    const terminalIds = connected.objects
      .filter((r) => r.parent?.kind === 'device' && r.parent.id === device.target.id)
      .map((r) => r.target.id);
    const deleted = new Set([device.target.id, ...terminalIds]);
    assert.ok(!equipment(removed).some((r) => deleted.has(r.target.id)));
    assert.equal(
      equipment(removed).filter((r) => r.target.kind === 'conductor').length,
      equipment(connected).filter((r) => r.target.kind === 'conductor').length - 1,
    );
    await p.getByRole('button', { name: 'Electrical explorer', exact: true }).click();
    assert.equal(
      await p.locator(`.tree-item[data-object="device:${device.target.id}"]`).count(),
      0,
    );
    assert.equal(
      await p.locator(`.tree-item[data-object="symbol:${symbol.target.id}"]`).count(),
      0,
    );
    assert.equal(routes(removed).length, routes(connected).length - 1);
    await undo(p);
    await until(async () =>
      (await snapshot(p)).scene.some((r) => r.target.id === symbol.target.id),
    );
    assert.deepEqual((await snapshot(p)).scene, connected.scene);
    assert.deepEqual(equipment(await snapshot(p)), equipment(connected));
    assert.equal(
      await p.locator(`.tree-item[data-object="device:${device.target.id}"]`).count(),
      1,
    );
    // Backspace uses the same registered operation on a graphical path, not native text undo.
    await p.getByRole('button', { name: 'Draw line', exact: true }).click();
    await p.locator('svg[data-primitive-tool="line"]').waitFor();
    const start = await world(p, 50, 10),
      end = await world(p, 65, 10);
    await p.mouse.move(start.x, start.y);
    await p.mouse.down();
    await p.mouse.move(end.x, end.y, { steps: 4 });
    await p.mouse.up();
    await until(async () => (await snapshot(p)).scene.some((r) => r.target.kind === 'polyline'));
    const withPath = await snapshot(p);
    const path = withPath.scene.find((r) => r.target.kind === 'polyline');
    const hit = p.locator(`.canvas [data-object="polyline:${path.target.id}"] .ink`);
    const location = await hit.evaluate((node) => {
      const p = node
        .getPointAtLength(node.getTotalLength() / 2)
        .matrixTransform(node.getScreenCTM());
      return { x: p.x, y: p.y };
    });
    await p.mouse.click(location.x, location.y);
    await p.locator('.canvas').focus();
    await p.keyboard.press('Backspace');
    await until(async () => !(await snapshot(p)).scene.some((r) => r.target.id === path.target.id));
    await undo(p);
    await until(async () => (await snapshot(p)).scene.some((r) => r.target.id === path.target.id));
    assert.deepEqual((await snapshot(p)).scene, withPath.scene);
    await redo(p);
    await until(async () => !(await snapshot(p)).scene.some((r) => r.target.id === path.target.id));
    // The visible command uses registry selection availability and supports exact redo.
    await body.click();
    await menuCommand(p, 'Edit', 'drawing.selection.remove_from_drawing');
    await until(
      async () => !(await snapshot(p)).scene.some((r) => r.target.id === symbol.target.id),
    );
    assert.deepEqual((await snapshot(p)).scene, removed.scene);
    await undo(p);
    await until(async () =>
      (await snapshot(p)).scene.some((r) => r.target.id === symbol.target.id),
    );
    await redo(p);
    await until(
      async () => !(await snapshot(p)).scene.some((r) => r.target.id === symbol.target.id),
    );
    assert.deepEqual(equipment(await snapshot(p)), equipment(connected));
    // Existing retained equipment can also be deleted explicitly from the electrical tree.
    await undo(p);
    await until(async () =>
      (await snapshot(p)).scene.some((r) => r.target.id === symbol.target.id),
    );
    await p
      .locator(`.tree-item[data-object="device:${device.target.id}"]`)
      .click({ button: 'right' });
    const objectMenu = p.getByRole('dialog', { name: 'Electrical object actions', exact: true });
    await objectMenu.getByRole('button', { name: 'Delete from project', exact: true }).click();
    await until(
      async () => !(await snapshot(p)).objects.some((r) => r.target.id === device.target.id),
    );
    assert.equal(
      await p.locator(`.tree-item[data-object="device:${device.target.id}"]`).count(),
      0,
    );
    assert.deepEqual((await snapshot(p)).scene, removed.scene);
    await undo(p);
    await until(async () =>
      (await snapshot(p)).objects.some((r) => r.target.id === device.target.id),
    );
    assert.deepEqual((await snapshot(p)).scene, connected.scene);
    assert.deepEqual((await snapshot(p)).objects, connected.objects);
    assert.deepEqual(p.errors, []);
    await p.close();
    await replaceProject(original);
  });
  test('empty subsystem containers can be deleted from the electrical tree with exact undo', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const p = await setup();
    try {
      await p.getByRole('button', { name: 'Electrical explorer', exact: true }).click();
      const before = await snapshot(p);
      const group = before.objects.find(
        (r) => r.target.kind === 'subsystem' && r.label === 'Sensor assembly',
      );
      assert.ok(group);
      const sensor = before.objects.find(
        (r) => r.target.kind === 'device' && r.parent?.id === group.target.id,
      );
      assert.ok(sensor);
      const remove = async (target) => {
        await p
          .locator(`.tree-item[data-object="${target.kind}:${target.id}"]`)
          .click({ button: 'right' });
        const popup = p.getByRole('dialog', { name: 'Electrical object actions', exact: true });
        await popup.getByRole('button', { name: 'Delete from project', exact: true }).click();
        await until(
          async () =>
            !(await snapshot(p)).objects.some(
              (r) => r.target.kind === target.kind && r.target.id === target.id,
            ),
        );
      };
      // A real nonempty assembly explains why deletion is unavailable.
      await p
        .locator(`.tree-item[data-object="subsystem:${group.target.id}"]`)
        .click({ button: 'right' });
      const blocked = p
        .getByRole('dialog', { name: 'Electrical object actions', exact: true })
        .getByRole('button', { name: 'Delete from project', exact: true });
      await until(async () =>
        (await blocked.getAttribute('title'))?.includes('Delete the subsystem’s equipment'),
      );
      assert.equal(await blocked.isDisabled(), true);
      await p.keyboard.press('Escape');
      await remove(sensor.target);
      const empty = await snapshot(p);
      assert.ok(
        empty.objects.some((r) => r.target.kind === 'subsystem' && r.target.id === group.target.id),
      );
      await remove(group.target);
      assert.equal(
        await p.locator(`.tree-item[data-object="subsystem:${group.target.id}"]`).count(),
        0,
      );
      assert.deepEqual((await snapshot(p)).scene, empty.scene);
      assert.ok((await snapshot(p)).objects.some((r) => r.target.id === group.parent.id));
      await undo(p);
      await until(async () =>
        (await snapshot(p)).objects.some(
          (r) => r.target.kind === 'subsystem' && r.target.id === group.target.id,
        ),
      );
      assert.deepEqual((await snapshot(p)).objects, empty.objects);
      assert.deepEqual((await snapshot(p)).scene, empty.scene);
      await redo(p);
      await until(
        async () =>
          !(await snapshot(p)).objects.some(
            (r) => r.target.kind === 'subsystem' && r.target.id === group.target.id,
          ),
      );
      assert.deepEqual(p.errors, []);
    } finally {
      await p.close();
      await replaceProject(original);
    }
  });
  test('Wire magnet highlights eligible real pins with a green pulse and accepts captured nearby clicks', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const p = await setup();
    await p.emulateMedia({ reducedMotion: 'no-preference' });
    const before = await snapshot(p);
    const source = before.scene.find(
      (r) => r.shape === 'anchor' && JSON.stringify(r.points) === '[[45,25]]',
    ).target.id;
    const destination = before.scene.find(
      (r) => r.shape === 'anchor' && JSON.stringify(r.points) === '[[85,45]]',
    ).target.id;
    const nearPin = async (x, y, side = 1) => {
      const center = await world(p, x, y);
      const scale = await p
        .locator('.canvas svg.drawing')
        .evaluate((svg) => Math.hypot(svg.getScreenCTM().a, svg.getScreenCTM().b));
      return { x: center.x + side * (1.25 * scale + 6), y: center.y };
    };
    const marker = (id) => p.locator(`.wire-connector-target[data-wire-connector="${id}"]`);
    const preview = () =>
      p.waitForResponse((response) => {
        const request = response.request().postDataJSON();
        return request?.type === 'wire' && request.request.operation === 'preview';
      });
    await begin(p);
    const a = await nearPin(45, 25),
      z = await nearPin(85, 45, -1);
    await p.mouse.move(a.x, a.y);
    await marker(source).waitFor();
    assert.match(await p.locator('.wire-target-hint').innerText(), /^Start at .+/);
    const feedback = await marker(source).evaluate((node) => {
      const style = getComputedStyle(node);
      return { stroke: style.stroke, animation: style.animationName, events: style.pointerEvents };
    });
    assert.deepEqual(feedback, {
      stroke: 'rgb(32, 167, 101)',
      animation: 'wire-connector-pulse',
      events: 'none',
    });
    assert.deepEqual((await snapshot(p)).revision, before.revision);
    const leave = preview();
    await p.mouse.move(a.x + 25, a.y);
    assert.equal((await (await leave).json()).ok.wire.connector, null);
    await until(async () => (await p.locator('.wire-connector-target').count()) === 0);
    // A late hover at B must never replace the identity captured by a near-click at A.
    let delayed = false;
    await p.route('**/bridge', async (route) => {
      const request = route.request().postDataJSON();
      if (request?.type === 'wire' && request.request.operation === 'preview' && !delayed) {
        delayed = true;
        await new Promise((r) => setTimeout(r, 250));
      }
      await route.continue();
    });
    await p.mouse.move(z.x, z.y);
    await p.mouse.click(a.x, a.y);
    await until(
      async () =>
        !(await p
          .locator('.wire-bar')
          .getByRole('button', { name: 'Flip bend', exact: true })
          .isDisabled()),
    );
    assert.equal(delayed, true);
    await p.unroute('**/bridge');
    assert.equal(
      await p.locator(`.canvas .move-preview[data-object="anchor:${source}"]`).count(),
      1,
    );
    let reply = preview();
    await p.mouse.move(a.x + 25, a.y);
    await reply;
    reply = preview();
    await p.mouse.move(a.x, a.y);
    assert.equal((await (await reply).json()).ok.wire.connector, null);
    assert.equal(await p.locator('.wire-connector-target').count(), 0);
    // The same padding is usable after zoom; only eligible destination pins pulse.
    const box = await p.locator('.canvas svg.drawing').getAttribute('viewBox');
    await p.mouse.wheel(0, -140);
    await until(
      async () => (await p.locator('.canvas svg.drawing').getAttribute('viewBox')) !== box,
    );
    const target = await nearPin(85, 45, -1);
    await p.mouse.move(target.x, target.y);
    await marker(destination).waitFor();
    assert.match(await p.locator('.wire-target-hint').innerText(), /^Connect to .+/);
    assert.equal(await p.locator('.wire-connector-target').count(), 1);
    await p.screenshot({ path: resolve(root, 'target/ui/wire-connector-snap.png') });
    await p.emulateMedia({ reducedMotion: 'reduce' });
    assert.equal(
      await marker(destination).evaluate((node) => getComputedStyle(node).animationName),
      'none',
    );
    assert.deepEqual((await snapshot(p)).revision, before.revision);
    await p.mouse.click(target.x, target.y);
    await until(async () => routes(await snapshot(p)).length === routes(before).length + 1);
    const ids = new Set(routes(before).map((r) => r.target.id));
    const route = routes(await snapshot(p)).find((r) => !ids.has(r.target.id));
    assert.deepEqual(route.points[0], [45, 25]);
    assert.deepEqual(route.points.at(-1), [85, 45]);
    assert.equal(await p.locator('.wire-connector-target').count(), 0);
    assert.deepEqual(p.errors, []);
    await p.close();
    await replaceProject(original);
  });

  registerWireJoins({
    setup,
    begin,
    click,
    world,
    snapshot,
    until,
    routes,
    undo,
    redo,
    project,
    replaceProject,
  });
  registerFloatingWires({
    setup,
    begin,
    click,
    world,
    snapshot,
    until,
    routes,
    undo,
    redo,
    project,
    replaceProject,
  });
  registerWireRoutePanels({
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
  });
  registerTerminationReview({
    setup,
    project,
    snapshot,
    routes,
    begin,
    click,
    until,
    replaceProject,
    undo,
  });

  test('Wire segment and vertex dragging preserve pins with final previews, cancellation and exact undo', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const p = await setup(true);
    const before = await snapshot(p);
    const old = new Set(routes(before).map((r) => r.target.id));
    await begin(p);
    await click(p, 45, 25);
    await click(p, 85, 25);
    await until(async () => routes(await snapshot(p)).some((r) => !old.has(r.target.id)));
    const wired = await snapshot(p);
    const wire = routes(wired).find((r) => !old.has(r.target.id));
    const current = async () =>
      routes(await snapshot(p)).find((r) => r.target.id === wire.target.id).points;
    const expectPoints = async (points) =>
      until(async () => JSON.stringify(await current()) === JSON.stringify(points));
    const drag = async (x, y, xx, yy) => {
      const from = await world(p, x, y),
        to = await world(p, xx, yy);
      await p.mouse.move(from.x, from.y);
      await p.mouse.down();
      await p.mouse.move(to.x, to.y, { steps: 4 });
      await p.mouse.up();
    };
    let delayed = false;
    await p.route('**/bridge', async (route) => {
      const request = route.request().postDataJSON();
      if (
        request?.type === 'route_segment' &&
        request.request.operation === 'preview' &&
        !delayed
      ) {
        delayed = true;
        await new Promise((r) => setTimeout(r, 200));
      }
      await route.continue();
    });
    await drag(65, 25, 65, 10);
    const lifted = [
      [45, 25],
      [45, 10],
      [85, 10],
      [85, 25],
    ];
    await expectPoints(lifted);
    assert.equal(delayed, true);
    await p.unroute('**/bridge');
    await drag(45, 17, 55, 17);
    const shifted = [
      [45, 25],
      [55, 25],
      [55, 10],
      [85, 10],
      [85, 25],
    ];
    await expectPoints(shifted);
    assert.deepEqual(equipment(await snapshot(p)), equipment(wired));
    await undo(p);
    await expectPoints(lifted);
    await undo(p);
    await expectPoints(wire.points);
    await redo(p);
    await expectPoints(lifted);
    await redo(p);
    await expectPoints(shifted);
    await until(
      async () => await p.getByRole('button', { name: 'Save project', exact: true }).isEnabled(),
    );
    const from = await world(p, 70, 10),
      to = await world(p, 70, 5);
    await p.mouse.move(from.x, from.y);
    await p.mouse.down();
    await p.mouse.move(to.x, to.y, { steps: 3 });
    await until(async () => (await p.locator('.move-preview').count()) > 0);
    assert.equal(await p.locator('.route-segment-bar').isVisible(), false);
    await p.keyboard.press('Escape');
    await p.mouse.up();
    await expectPoints(shifted);
    // The registered action opens the same rule with exact numeric input.
    await click(p, 70, 10);
    await until(
      async () =>
        await p.locator('.menubar [data-action="drawing.route.edit_segment"]').isEnabled(),
    );
    await menuCommand(p, 'Edit', 'drawing.route.edit_segment');
    const bar = p.locator('.route-segment-bar');
    await bar.getByRole('combobox', { name: 'Wire segment', exact: true }).selectOption('2');
    await until(async () =>
      (await bar.locator('.move-coordinate:visible').getAttribute('aria-label')).includes('Y'),
    );
    const coordinate = bar.locator('.move-coordinate:visible');
    await coordinate.fill('invalid');
    await until(
      async () => await bar.getByRole('button', { name: 'Apply', exact: true }).isDisabled(),
    );
    await coordinate.fill('8 mm');
    await until(
      async () => !(await bar.getByRole('button', { name: 'Apply', exact: true }).isDisabled()),
    );
    await bar.getByRole('button', { name: 'Apply', exact: true }).click();
    await expectPoints([
      [45, 25],
      [55, 25],
      [55, 8],
      [85, 8],
      [85, 25],
    ]);
    const after = await snapshot(p);
    assert.deepEqual(equipment(after), equipment(wired));
    assert.deepEqual(
      after.scene.filter((r) => r.target.kind !== 'route'),
      before.scene.filter((r) => r.target.kind !== 'route'),
    );
    assert.equal(await p.locator('.route-vertex-handle').count(), 3);
    await drag(55, 8, 60, 5);
    const movedVertex = [
      [45, 25],
      [55, 25],
      [55, 5],
      [85, 5],
      [85, 25],
    ];
    await expectPoints(movedVertex);
    assert.deepEqual(equipment(await snapshot(p)), equipment(wired));
    await undo(p);
    await expectPoints(routes(after).find((r) => r.target.id === wire.target.id).points);
    await redo(p);
    await expectPoints(movedVertex);
    // The Rust revision can arrive before the canvas has restored its grips after Redo.
    await until(
      async () => await p.getByRole('button', { name: 'Save project', exact: true }).isEnabled(),
    );
    await p
      .locator(`.route-handles[data-object="route:${wire.target.id}"] circle[cx="55"][cy="5"]`)
      .waitFor();
    const vertexFrom = await world(p, 55, 5),
      vertexTo = await world(p, 62, 9);
    await p.mouse.move(vertexFrom.x, vertexFrom.y);
    await p.mouse.down();
    await p.mouse.move(vertexTo.x, vertexTo.y, { steps: 3 });
    await until(async () => (await p.locator('.move-preview').count()) > 0);
    assert.equal(await bar.isVisible(), false);
    await p.keyboard.press('Escape');
    await p.mouse.up();
    await expectPoints(movedVertex);
    // Numeric vertex edits use the same original path and bypass the drawing grid.
    await until(
      async () =>
        await p.locator('.menubar [data-action="drawing.route.edit_segment"]').isEnabled(),
    );
    await menuCommand(p, 'Edit', 'drawing.route.edit_segment');
    await bar.getByRole('combobox', { name: 'Wire segment', exact: true }).selectOption('v:1');
    const vertexX = bar.getByRole('textbox', { name: /^Wire vertex X \(/ });
    const vertexY = bar.getByRole('textbox', { name: /^Wire vertex Y \(/ });
    await vertexX.waitFor();
    await vertexX.fill('55.001 mm');
    await vertexY.fill('24.001 mm');
    await until(
      async () => !(await bar.getByRole('button', { name: 'Apply', exact: true }).isDisabled()),
    );
    await bar.getByRole('button', { name: 'Apply', exact: true }).click();
    // The requested waypoint lies on the new vertical leg; it must not survive
    // as a redundant stored vertex. The exact X coordinate and both fixed ends do.
    await expectPoints([
      [45, 25],
      [55.001, 25],
      [55.001, 5],
      [55, 5],
      [85, 5],
      [85, 25],
    ]);
    const exact = await current();
    assert.deepEqual(exact[0], [45, 25]);
    assert.deepEqual(exact.at(-1), [85, 25]);
    await undo(p);
    await expectPoints(movedVertex);
    await p.screenshot({ path: resolve(root, 'target/ui/wire-segment-drag.png') });
    assert.deepEqual(p.errors, []);
    await p.close();
    await replaceProject(original);
  });
  test('Project diagnostics locates free terminal drafts and requires refresh after edits', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const p = await setup();
    const before = await snapshot(p);
    await p
      .locator('.menubar .menu')
      .filter({ has: p.locator('summary', { hasText: 'Reports' }) })
      .locator('summary')
      .click();
    await p.getByRole('button', { name: 'Project diagnostics', exact: true }).click();
    const panel = p.locator('.report-pane');
    await panel.getByText('Draft information', { exact: false }).waitFor();
    const rows = panel.locator('tr').filter({ hasText: '-UI-WIRE-A' });
    assert.equal(await rows.count(), 2);
    const target = await rows.first().getAttribute('data-diagnostic');
    assert.match(target, /^terminal:/);
    const location = rows
      .first()
      .getByRole('button', { name: /Locate on/ })
      .first();
    await location.click();
    await p.locator('.canvas [data-object^="anchor:"].selected').waitFor();
    assert.deepEqual((await snapshot(p)).revision, before.revision);
    assert.equal(await panel.locator('tr').filter({ hasText: '-UI-WIRE-A' }).count(), 2);
    await begin(p);
    await click(p, 45, 25);
    await click(p, 85, 45);
    await until(async () => equipment(await snapshot(p)).length > equipment(before).length);
    await panel.getByText('The document changed.', { exact: false }).waitFor();
    assert.equal(await panel.locator('tr').count(), 0);
    await panel.getByRole('button', { name: 'Refresh diagnostics', exact: true }).click();
    await until(
      async () => (await panel.locator('tr').filter({ hasText: '-UI-WIRE-A' }).count()) === 1,
    );
    assert.equal(await panel.locator('tr').filter({ hasText: '-UI-WIRE-B' }).count(), 1);
    await undo(p);
    await panel.getByRole('button', { name: 'Refresh diagnostics', exact: true }).click();
    await until(
      async () => (await panel.locator('tr').filter({ hasText: '-UI-WIRE-A' }).count()) === 2,
    );
    assert.deepEqual(p.errors, []);
    await p.close();
    await replaceProject(original);
  });
  test('W chooses a real conductor, selects an existing route or restores geometry without new equipment', async () => {
    const original = JSON.parse(await readFile(project(), 'utf8'));
    const p = await setup();
    const before = await snapshot(p);
    await begin(p);
    await click(p, 45, 25);
    await click(p, 85, 45);
    await until(async () => routes(await snapshot(p)).length === routes(before).length + 1);
    const connected = await snapshot(p);
    const wire = routes(connected).find(
      (r) => !routes(before).some((old) => old.target.id === r.target.id),
    );
    const start = async () => {
      // Local cancellation clears its preview before the serialized Rust acknowledgement.
      await until(
        async () => !(await p.locator('.quick-access [data-action="document.save"]').isDisabled()),
      );
      await p.locator('.canvas').focus();
      await p.keyboard.press('w');
      await p.locator('svg[data-wire-tool="route"]').waitFor();
    };
    const choose = async () => {
      const select = p.getByRole('combobox', { name: 'Existing conductor', exact: true });
      const value = await select
        .locator('option')
        .filter({ hasText: '-UI-WIRE-A' })
        .getAttribute('value');
      await select.selectOption(value);
    };
    // Cancellation wins even when Rust has resolved an already-routed choice and its reply is delayed.
    await click(p, 110, 90);
    await until(async () => (await p.locator('.canvas [data-object].selected').count()) === 0);
    let releaseChoice;
    const held = new Promise((resolve) => {
      releaseChoice = resolve;
    });
    let choiceResolved = false;
    await p.route('**/bridge', async (route) => {
      const request = route.request().postDataJSON();
      if (request?.type === 'wire' && request.request.operation === 'choose' && !choiceResolved) {
        const response = await route.fetch();
        choiceResolved = true;
        await held;
        await route.fulfill({ response });
      } else await route.continue();
    });
    await start();
    await choose();
    await until(() => choiceResolved);
    await p.locator('.canvas').focus();
    await p.keyboard.press('Escape');
    await p.locator('svg[data-wire-tool]').waitFor({ state: 'detached' });
    releaseChoice();
    await p.locator('.status-message').filter({ hasText: 'cancelled' }).waitFor();
    await p.evaluate(() => new Promise(requestAnimationFrame));
    await p.unroute('**/bridge');
    assert.equal(await p.locator('.canvas [data-object].selected').count(), 0);
    assert.deepEqual((await snapshot(p)).revision, connected.revision);
    await start();
    await choose();
    await p.locator(`.canvas [data-object="route:${wire.target.id}"].selected`).waitFor();
    assert.deepEqual((await snapshot(p)).revision, connected.revision);
    await p.keyboard.press('Delete');
    await until(async () => routes(await snapshot(p)).length === routes(before).length);
    const deleted = await snapshot(p);
    assert.deepEqual(equipment(deleted), equipment(connected));
    await start();
    await p.keyboard.press('Escape');
    await p.locator('svg[data-wire-tool]').waitFor({ state: 'detached' });
    assert.deepEqual((await snapshot(p)).revision, deleted.revision);
    await start();
    await choose();
    await until(
      async () =>
        await p.getByRole('combobox', { name: 'Existing conductor', exact: true }).isDisabled(),
    );
    await exposeDrawingPoints(p, [
      [40, 20],
      [90, 60],
    ]);
    // Reverse click order must retain conductor A/B identity.
    await click(p, 85, 45);
    await click(p, 70, 60);
    await click(p, 45, 25);
    await until(async () => routes(await snapshot(p)).length === routes(connected).length);
    const rerouted = await snapshot(p);
    assert.deepEqual(equipment(rerouted), equipment(connected));
    const route = routes(rerouted).find(
      (r) => !routes(before).some((old) => old.target.id === r.target.id),
    );
    assert.deepEqual(route.points[0], wire.points[0]);
    assert.deepEqual(route.points.at(-1), wire.points.at(-1));
    await undo(p);
    await until(async () => routes(await snapshot(p)).length === routes(deleted).length);
    await redo(p);
    await until(async () => routes(await snapshot(p)).length === routes(rerouted).length);
    assert.deepEqual(routes(await snapshot(p)), routes(rerouted));
    assert.deepEqual(p.errors, []);
    await p.close();
    await replaceProject(original);
  });
}
