/** Passive line alignment feedback. All coordinates come from the current drawing preview. */
export function paintLineAlignmentGuide(
  svg: SVGSVGElement,
  start: [string, string],
  end: [string, string],
) {
  const matrix = svg.getScreenCTM();
  if (!matrix) return;
  const scale = Math.hypot(matrix.a, matrix.b);
  if (!scale || !Number.isFinite(scale)) return;

  const [x, y] = start.map((value) => Number(value) / 1000);
  const [endX, endY] = end.map((value) => Number(value) / 1000);
  const dx = endX - x;
  const dy = endY - y;
  const tolerance = 4 / scale;
  const horizontal = Math.abs(dy) <= tolerance && Math.abs(dx) > tolerance;
  const vertical = Math.abs(dx) <= tolerance && Math.abs(dy) > tolerance;
  if (!horizontal && !vertical) return;

  const guide = document.createElementNS('http://www.w3.org/2000/svg', 'line');
  guide.classList.add('draft-alignment-guide');
  guide.dataset.alignment = horizontal ? 'horizontal' : 'vertical';
  guide.setAttribute('aria-hidden', 'true');

  // Extend past both ends so the guide remains visible when the line is exactly on-axis.
  const before = 8 / scale;
  const after = 20 / scale;
  const direction = Math.sign(horizontal ? dx : dy);
  guide.setAttribute('x1', String(horizontal ? x - direction * before : x));
  guide.setAttribute('y1', String(vertical ? y - direction * before : y));
  guide.setAttribute('x2', String(horizontal ? endX + direction * after : x));
  guide.setAttribute('y2', String(vertical ? endY + direction * after : y));
  svg.append(guide);
}
