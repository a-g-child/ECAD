import { roundedOutline } from './shared/drawing/rounded-rectangle';
/** Retained artwork rendering shared by sheets, symbol editors and library previews. */
import { linePattern } from './shared/drawing/line-pattern';
import type { SymbolArtwork, LinePattern } from './bridge/types';
import { textAppearance, textAnchorBaseline } from './text-appearance';
import { renderText } from './text';
const ns = 'http://www.w3.org/2000/svg';
export function renderSymbolArtwork(
  group: SVGGElement,
  artwork: SymbolArtwork[],
  x: number,
  y: number,
  colour: string,
  width: number,
  pattern?: LinePattern,
) {
  for (const item of artwork) {
    const s = item.shape;
    let node: SVGElement;
    if (s.kind === 'path') {
      const points = s.points.map(([a, b]): [number, number] => [
        x + Number(a) / 1000,
        y + Number(b) / 1000,
      ]);
      const rounded = roundedOutline(points, item.corner_radii);
      const p = document.createElementNS(ns, rounded ? 'path' : 'polyline');
      p.setAttribute(rounded ? 'd' : 'points', rounded ?? points.map((p) => p.join(',')).join(' '));
      node = p;
    } else if (s.kind === 'ellipse') {
      const e = document.createElementNS(ns, 'ellipse');
      const [ax, ay] = s.a.map(Number),
        [bx, by] = s.b.map(Number);
      e.setAttribute('cx', String(x + (ax + bx) / 2000));
      e.setAttribute('cy', String(y + (ay + by) / 2000));
      e.setAttribute('rx', String(Math.abs(ax - bx) / 2000));
      e.setAttribute('ry', String(Math.abs(ay - by) / 2000));
      node = e;
    } else {
      const t = document.createElementNS(ns, 'text');
      const height = Number(s.height) / 1000,
        tx = x + Number(s.anchor[0]) / 1000,
        ty = textAnchorBaseline(
          s.content,
          y + Number(s.anchor[1]) / 1000,
          height,
          s.format.vertical ?? undefined,
        );
      for (const [k, v] of Object.entries(
        textAppearance(
          s.format,
          s.font,
          height,
          `#${s.colour.map((v) => v.toString(16).padStart(2, '0')).join('')}`,
        ).attrs,
      ))
        t.setAttribute(k, String(v));
      t.setAttribute('x', String(tx));
      t.setAttribute('y', String(ty));
      t.setAttribute('font-size', String(height));
      renderText(t, s.content, tx, ty, height);
      node = t;
    }
    node.dataset.symbolArtwork = item.id;
    if (s.kind !== 'text') {
      node.classList.add('symbol-stroke');
      node.setAttribute('fill', 'none');
      node.setAttribute('stroke', colour);
      node.setAttribute('stroke-width', String(width));
      for (const [key, value] of Object.entries(linePattern(item.line_pattern ?? pattern, width)))
        node.setAttribute(key, value);
      node.setAttribute('stroke-linejoin', 'round');
    } else node.classList.add('symbol-artwork-text');
    group.append(node);
  }
}
