/** Shared vector previews for selected bodies, placement and cached library thumbnails. */
import type { SymbolBody } from '../../bridge/types';
import { renderSymbol, renderSymbolPins } from '../../symbol-render';
const ns = 'http://www.w3.org/2000/svg';
export function fitSymbolPreview(svg: SVGSVGElement) {
  const group = svg.firstElementChild as SVGGElement | null;
  if (!group?.isConnected) return;
  const b = group.getBBox();
  if (b.width || b.height)
    svg.setAttribute(
      'viewBox',
      `${b.x - 5} ${b.y - 5} ${Math.max(1, b.width) + 10} ${Math.max(1, b.height) + 10}`,
    );
}
export function paintSymbolPreview(svg: SVGSVGElement, body: SymbolBody) {
  svg.replaceChildren();
  const group = document.createElementNS(ns, 'g');
  const strokes = body.strokes.map((path) =>
    path.map(([x, y]) => [Number(x) / 1000, Number(y) / 1000] as [number, number]),
  );
  renderSymbol(group, {
    target: { kind: 'symbol-draft', id: 'preview' },
    view: '',
    label: '',
    shape: 'symbol',
    points: [[0, 0]],
    colour: '#343c43',
    width: 0.25,
    text_height: 2.5,
    font: 'sans-serif',
    symbol: { strokes, artwork: body.artwork, text_colour: '#343c43' },
  });
  renderSymbolPins(
    group,
    body.pins.map((pin) => ({
      ...pin,
      position: [Number(pin.position[0]) / 1000, Number(pin.position[1]) / 1000],
    })),
  );
  svg.append(group);
  const points = [
    ...strokes.flat(),
    ...body.artwork
      .flatMap((a) =>
        a.shape.kind === 'path'
          ? a.shape.points
          : a.shape.kind === 'ellipse'
            ? [a.shape.a, a.shape.b]
            : [a.shape.anchor],
      )
      .map((p) => p.map((v) => Number(v) / 1000)),
    ...body.pins.map((pin) => pin.position.map((v) => Number(v) / 1000)),
  ];
  const minX = Math.min(...points.map((p) => p[0])),
    maxX = Math.max(...points.map((p) => p[0]));
  const minY = Math.min(...points.map((p) => p[1])),
    maxY = Math.max(...points.map((p) => p[1]));
  svg.setAttribute(
    'viewBox',
    `${minX - 5} ${minY - 5} ${Math.max(1, maxX - minX) + 10} ${Math.max(1, maxY - minY) + 14}`,
  );
  requestAnimationFrame(() => {
    if (svg.isConnected) fitSymbolPreview(svg);
  });
}
