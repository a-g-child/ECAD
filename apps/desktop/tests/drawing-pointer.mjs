/** Pointer fixtures pan through real input so targets are exposed beside floating tool panels. */
import assert from 'node:assert/strict';

async function drawingPoint(p, point) {
  return p.locator('svg.drawing').evaluate((svg, point) => {
    const q = new DOMPoint(...point).matrixTransform(svg.getScreenCTM());
    return { x: q.x, y: q.y };
  }, point);
}

/** Expose the complete gesture before clicking; never bypass chrome with synthetic SVG events. */
export async function exposeDrawingPoints(p, points) {
  const layout = await p.locator('svg.drawing').evaluate((svg, points) => {
    // CSS variables contain calc() expressions: measure actual mounted surfaces instead.
    const canvas = svg.getBoundingClientRect();
    const left = document.querySelector('.editor-surface:not([hidden]) > .project-pane');
    const right = document.querySelector('.editor-surface:not([hidden]) > .inspector-pane');
    const ribbon = document.querySelector('.ribbon').getBoundingClientRect();
    const tabs = document.querySelector('.editor-surface:not([hidden]) > .drawing-tabs');
    const panels = [...document.querySelectorAll('.placement-pane > .move-bar')]
      .filter((n) => n.getClientRects().length)
      .map((n) => n.getBoundingClientRect());
    const reports = [...document.querySelectorAll('.report-pane')]
      .filter((n) => n.getClientRects().length)
      .map((n) => n.getBoundingClientRect());
    const safe = {
      left: Math.max(canvas.left, left?.getBoundingClientRect().right ?? canvas.left) + 16,
      right: Math.min(canvas.right, right?.getBoundingClientRect().left ?? canvas.right) - 16,
      top: Math.max(canvas.top, ribbon.bottom, ...panels.map((b) => b.bottom)) + 20,
      bottom:
        Math.min(
          canvas.bottom,
          tabs?.getBoundingClientRect().top ?? canvas.bottom,
          ...reports.map((b) => b.top),
        ) - 16,
    };
    const screen = points.map((point) =>
      new DOMPoint(...point).matrixTransform(svg.getScreenCTM()),
    );
    return {
      safe,
      minX: Math.min(...screen.map((q) => q.x)),
      maxX: Math.max(...screen.map((q) => q.x)),
      minY: Math.min(...screen.map((q) => q.y)),
      maxY: Math.max(...screen.map((q) => q.y)),
    };
  }, points);
  const { safe, minX, maxX, minY, maxY } = layout;
  assert.ok(
    maxX - minX < safe.right - safe.left && maxY - minY < safe.bottom - safe.top,
    `Gesture must fit exposed canvas: ${JSON.stringify(layout)}`,
  );
  if (minX >= safe.left && maxX <= safe.right && minY >= safe.top && maxY <= safe.bottom) return;
  const from = { x: (safe.left + safe.right) / 2, y: (safe.top + safe.bottom) / 2 };
  const to = { x: from.x + from.x - (minX + maxX) / 2, y: from.y + from.y - (minY + maxY) / 2 };
  assert.equal(
    await p
      .locator('svg.drawing')
      .evaluate((svg, q) => svg.contains(document.elementFromPoint(q.x, q.y)), from),
    true,
  );
  await p.mouse.move(from.x, from.y);
  await p.mouse.down({ button: 'middle' });
  await p.mouse.move(to.x, to.y, { steps: 3 });
  await p.mouse.up({ button: 'middle' });
  for (const point of points) {
    const q = await drawingPoint(p, point);
    assert.equal(
      await p
        .locator('svg.drawing')
        .evaluate((svg, q) => svg.contains(document.elementFromPoint(q.x, q.y)), q),
      true,
      `Drawing point ${point} must receive real pointer input`,
    );
  }
}
