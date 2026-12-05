import { arcOutline } from '../../shared/drawing/circular-arc';
import { roundedOutline } from '../../shared/drawing/rounded-rectangle';
import { sheetEllipse } from '../../shared/drawing/sheet-ellipse';
import { renderTerminalAnchor } from '../../symbol-pin-render';
/** Read-only electrical review uses the normal symbol and pin renderers. */
import type { SceneRow } from '../../bridge/types';
import { renderSymbol } from '../../symbol-render';
const ns = 'http://www.w3.org/2000/svg';
export function paintAdoptionScene(svg: SVGSVGElement, rows: SceneRow[]) {
  svg.replaceChildren();
  const group = document.createElementNS(ns, 'g');
  svg.append(group);
  for (const row of rows) {
    if (row.shape === 'symbol' && row.symbol) renderSymbol(group, row);
    else if (row.shape === 'ellipse') group.append(sheetEllipse(row));
    else if (row.shape === 'path' || row.shape === 'arc') {
      const outline =
        row.shape === 'arc' ? arcOutline(row.points) : roundedOutline(row.points, row.corner_radii);
      const path = document.createElementNS(ns, outline ? 'path' : 'polyline');
      path.setAttribute(
        outline ? 'd' : 'points',
        outline ?? row.points.map((p) => p.join(',')).join(' '),
      );
      path.setAttribute('fill', 'none');
      path.setAttribute('stroke', row.colour);
      path.setAttribute('stroke-width', String(row.width));
      group.append(path);
    } else if (row.shape === 'anchor') renderTerminalAnchor(group, row);
  }
  requestAnimationFrame(() => {
    if (!group.isConnected) return;
    const b = group.getBBox();
    svg.setAttribute(
      'viewBox',
      `${b.x - 5} ${b.y - 5} ${Math.max(1, b.width) + 10} ${Math.max(1, b.height) + 10}`,
    );
  });
}
