/** Real three-pin connector drag must produce distinct bend channels and one exact undo. */
import assert from 'node:assert/strict';
import { exposeDrawingPoints } from './drawing-pointer.mjs';
const identity = (n) => 'f'.repeat(24) + n.toString(16).padStart(8, '0');
export function parallelWireFixture(saved) {
  const data = structuredClone(saved);
  data.schema_version = 34;
  data.symbols.schema_version = 4;
  const oldAnchors = new Set(
    data.symbols.representations.flatMap((r) => r.pins.map((p) => p.anchor)),
  );
  const reference = { definition: identity(6001), revision: identity(6002) };
  data.symbols.revisions.push({
    reference,
    name: 'Parallel three-pin connector',
    strokes_um: [
      [
        [-20000, -5000],
        [-5000, -5000],
        [-5000, 25000],
        [-20000, 25000],
        [-20000, -5000],
      ],
      ...[0, 10000, 20000].map((v) => [
        [-10000, v],
        [0, v],
      ]),
    ],
    pins: [0, 1, 2].map((i) => ({
      id: identity(6601 + i),
      label: String(i + 1),
      position_um: [0, i * 10000],
    })),
  });
  const sample = data.symbols.representations[0];
  data.symbols.representations = [0, 1].map((bank) => {
    const device = identity(6201 + bank);
    const terminals = [0, 1, 2].map((i) => ({
      id: identity(6301 + bank * 10 + i),
      number: String(i + 1),
    }));
    data.devices.push({
      id: device,
      designation: `-Parallel${bank + 1}`,
      terminals,
      subsystem: null,
    });
    return {
      ...structuredClone(sample),
      id: identity(6101 + bank),
      symbol: reference,
      device,
      origin_um: [50000 + bank * 100000, 10000],
      mirrored: [bank === 1, false],
      pins: terminals.map((t, i) => ({
        pin: identity(6601 + i),
        terminal: t.id,
        anchor: identity(6401 + bank * 10 + i),
      })),
    };
  });
  data.drawing.anchors = data.drawing.anchors.filter((a) => !oldAnchors.has(a.id));
  for (const r of data.symbols.representations) {
    for (const [i, pin] of r.pins.entries())
      data.drawing.anchors.push({
        id: pin.anchor,
        terminal: pin.terminal,
        view: r.view,
        position_um: [r.origin_um[0], 10000 + i * 10000],
      });
  }
  data.drawing.routes = [];
  for (let i = 0; i < 3; i++) {
    const id = identity(6501 + i),
      a = data.symbols.representations[0].pins[i],
      b = data.symbols.representations[1].pins[i];
    data.conductors.push({ id, a: a.terminal, b: b.terminal });
    data.drawing.routes.push({
      id,
      view: sample.view,
      conductor: id,
      anchors: [a.anchor, b.anchor],
      mode: 'orthogonal',
      points_um: [
        [50000, 10000 + i * 10000],
        [150000, 10000 + i * 10000],
      ],
      appearance: data.drawing.route_creation,
    });
  }
  return data;
}
export async function assertParallelWireSpacing({
  saved,
  page,
  replaceProject,
  snapshot,
  until,
  pressAction,
}) {
  let p;
  try {
    const data = parallelWireFixture(saved);
    await replaceProject(data);
    p = await page({ electrical: false });
    const before = await snapshot(p);
    await exposeDrawingPoints(p, [
      [25, 0],
      [180, 100],
    ]);
    const body = p.locator(`svg.drawing [data-object="symbol:${identity(6102)}"] .symbol-bounds`);
    const box = await body.boundingBox();
    const grab = { x: box.x + box.width / 2, y: box.y + box.height / 2 };
    const delta = await p.locator('svg.drawing').evaluate((svg) => {
      const a = new DOMPoint(0, 0).matrixTransform(svg.getScreenCTM());
      const b = new DOMPoint(0, 50).matrixTransform(svg.getScreenCTM());
      return { x: b.x - a.x, y: b.y - a.y };
    });
    await p.mouse.move(grab.x, grab.y);
    await p.mouse.down();
    await p.mouse.move(grab.x + delta.x, grab.y + delta.y, { steps: 10 });
    const ink = (i) =>
      p
        .locator(`svg.drawing [data-object="route:${identity(6501 + i)}"] polyline.ink`)
        .getAttribute('points');
    await until(async () => (await ink(0))?.endsWith('150,60'));
    const preview = await Promise.all([0, 1, 2].map(ink));
    assert.deepEqual((await snapshot(p)).scene, before.scene);
    await p.mouse.up();
    await until(async () => (await snapshot(p)).revision.sequence !== before.revision.sequence);
    const after = await snapshot(p);
    assert.deepEqual(await Promise.all([0, 1, 2].map(ink)), preview);
    for (let i = 0; i < 3; i++) {
      const row = after.scene.find(
        (r) => r.target.kind === 'route' && r.target.id === identity(6501 + i),
      );
      const lane = 75 - i * 10,
        v = 10 + i * 10;
      const expected = [
        [50, v],
        [lane, v],
        [lane, v + 50],
        [150, v + 50],
      ];
      assert.deepEqual(row.points, expected);
      assert.equal(row.route_conductor, identity(6501 + i));
    }
    await p.screenshot({ path: '../../target/ui/parallel-wire-spacing.png' });
    await pressAction(p, 'Undo');
    assert.deepEqual((await snapshot(p)).scene, before.scene);
    await pressAction(p, 'Redo');
    assert.deepEqual((await snapshot(p)).scene, after.scene);
    assert.deepEqual(p.errors, []);
  } finally {
    if (p) await p.close();
    await replaceProject(saved);
  }
}
