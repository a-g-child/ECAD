/** Regression for enclosure selections containing mirrored bodies, their pins and explicit wires. */
import assert from 'node:assert/strict';
import { exposeDrawingPoints } from './drawing-pointer.mjs';
export async function assertWiredGroupDrag({
  saved,
  page,
  replaceProject,
  snapshot,
  until,
  pressAction,
}) {
  const fixture = structuredClone(saved);
  const representations = fixture.symbols.representations;
  const a = representations[0].pins[0];
  const b = representations[1].pins.find((p) => p.terminal !== a.terminal);
  const position = (id) => fixture.drawing.anchors.find((p) => p.id === id).position_um;
  const start = position(a.anchor),
    end = position(b.anchor);
  const middle = Math.round((start[0] + end[0]) / 2);
  const id = 'eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee';
  fixture.conductors.push({ id, a: a.terminal, b: b.terminal });
  // Keep the enclosure start clear of the unrelated demo wires and their wide hit strokes.
  fixture.drawing.routes = [];
  fixture.drawing.routes.push({
    id,
    view: representations[0].view,
    conductor: id,
    anchors: [a.anchor, b.anchor],
    mode: 'orthogonal',
    appearance: fixture.drawing.route_creation,
    points_um: [
      start,
      [middle, start[1]],
      [middle, start[1] + 5000],
      [end[0], start[1] + 5000],
      end,
    ],
  });
  let p;
  try {
    await replaceProject(fixture);
    p = await page({ electrical: false });
    const before = await snapshot(p);
    const ids = new Set([
      ...representations.map((r) => `symbol:${r.id}`),
      ...representations.flatMap((r) => r.pins.map((pin) => `anchor:${pin.anchor}`)),
      ...representations.flatMap((r) => r.pins.map((pin) => `object_label:anchor:${pin.anchor}`)),
      `route:${id}`,
    ]);
    const key = (row) => `${row.target.kind}:${row.target.id}`;
    const rows = before.scene.filter((r) => ids.has(key(r)));
    const points = rows.flatMap((r) =>
      r.symbol
        ? r.symbol.strokes.flat().map(([x, y]) => [x + r.points[0][0], y + r.points[0][1]])
        : r.points,
    );
    const from = [
      Math.min(...points.map((q) => q[0])) - 4,
      Math.min(...points.map((q) => q[1])) - 4,
    ];
    const to = [Math.max(...points.map((q) => q[0])) + 4, Math.max(...points.map((q) => q[1])) + 4];
    await exposeDrawingPoints(p, [from, to, [to[0] + 15, to[1] + 15]]);
    const screen = (q) =>
      p.locator('svg.drawing').evaluate((svg, q) => {
        const point = new DOMPoint(...q).matrixTransform(svg.getScreenCTM());
        return { x: point.x, y: point.y };
      }, q);
    const first = await screen(from),
      last = await screen(to);
    await p.mouse.move(first.x, first.y);
    await p.mouse.down();
    await p.mouse.move(last.x, last.y, { steps: 8 });
    await p.mouse.up();
    await until(async () => (await p.locator('svg.drawing [data-object].selected').count()) > 0);
    const selected = await p
      .locator('svg.drawing [data-object].selected')
      .evaluateAll((nodes) => nodes.map((n) => n.dataset.object).sort());
    assert.deepEqual(selected, [...ids].sort());
    // Start a drag on the body, on the wire, then on a selected owned pin.
    for (const kind of ['symbol', 'route', 'anchor']) {
      const revision = (await snapshot(p)).revision.sequence;
      let grab;
      if (kind === 'symbol') {
        const box = await p
          .locator(`svg.drawing [data-object="symbol:${representations[0].id}"] .symbol-bounds`)
          .boundingBox();
        grab = { x: box.x + box.width / 2, y: box.y + box.height / 2 };
      } else if (kind === 'anchor') grab = await screen(start.map((v) => v / 1000));
      else {
        // Random occurrence order can put the first wire leg behind a symbol body.
        // Choose an actually exposed section through real browser hit testing.
        const vertices = fixture.drawing.routes[0].points_um;
        for (let i = 1; i < vertices.length && !grab; i++) {
          for (const fraction of [0.25, 0.5, 0.75]) {
            const q = vertices[i].map(
              (v, axis) => (vertices[i - 1][axis] + (v - vertices[i - 1][axis]) * fraction) / 1000,
            );
            const candidate = await screen(q);
            const hit = await p.evaluate(
              ({ x, y }) =>
                document
                  .elementFromPoint(x, y)
                  ?.closest('[data-object]')
                  ?.getAttribute('data-object'),
              candidate,
            );
            if (hit === `route:${id}`) {
              grab = candidate;
              break;
            }
          }
        }
        assert.ok(grab, 'The connected wire must have a visible, exposed drag section');
      }
      const hit = await p.evaluate(
        ({ x, y }) =>
          document.elementFromPoint(x, y)?.closest('[data-object]')?.getAttribute('data-object'),
        grab,
      );
      assert.equal(
        hit,
        `${kind}:${kind === 'symbol' ? representations[0].id : kind === 'route' ? id : a.anchor}`,
      );
      await p.mouse.move(grab.x, grab.y);
      await p.mouse.down();
      await p.mouse.move(grab.x + 25, grab.y + 18, { steps: 6 });
      await p.mouse.up();
      await until(async () => (await snapshot(p)).revision.sequence !== revision);
      const after = await snapshot(p);
      const moved = after.scene.find((r) => key(r) === `symbol:${representations[0].id}`);
      const old = rows.find((r) => key(r) === key(moved));
      const delta = moved.points[0].map((v, i) => Math.round((v - old.points[0][i]) * 1000));
      assert.ok(delta.some((v) => v !== 0));
      for (const row of rows) {
        const actual = after.scene.find((r) => key(r) === key(row));
        assert.deepEqual(
          actual.points.map((q) => q.map((v) => Math.round(v * 1000))),
          row.points.map((q) => q.map((v, i) => Math.round(v * 1000) + delta[i])),
        );
        assert.deepEqual(actual.symbol, row.symbol);
        assert.deepEqual(actual.symbol_pin, row.symbol_pin);
      }
      if (kind === 'route') await p.screenshot({ path: '../../target/ui/wired-group-drag.png' });
      assert.equal(await p.locator('.move-bar:not([hidden])').count(), 0);
      assert.equal(await p.locator('svg.drawing [data-object].selected').count(), ids.size);
      await pressAction(p, 'Undo');
      assert.deepEqual((await snapshot(p)).scene, before.scene);
      await pressAction(p, 'Redo');
      assert.deepEqual((await snapshot(p)).scene, after.scene);
      await pressAction(p, 'Undo');
    }
    assert.deepEqual(p.errors, []);
  } catch (error) {
    if (p) await p.screenshot({ path: '../../target/ui/wired-group-drag-error.png' });
    throw error;
  } finally {
    if (p) await p.close();
    await replaceProject(saved);
  }
}
