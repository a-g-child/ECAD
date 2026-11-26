/** Definition rendering and origin overlay, using the same artwork renderer as placed symbols. */
import type { SymbolEditorRow, Reply } from '../../bridge/types';
import { renderSymbol, renderSymbolPins } from '../../symbol-render';
import { SymbolGeometry, type SymbolSelection } from './symbol-geometry';
const ns = 'http://www.w3.org/2000/svg';
export function paintSymbolCanvas(
  svg: SVGSVGElement,
  view: SymbolEditorRow,
  selection: SymbolSelection[],
  geometry: SymbolGeometry,
  preview?: NonNullable<Reply['symbol_primitive']>,
) {
  svg.replaceChildren();
  const group = document.createElementNS(ns, 'g');
  const artwork = preview?.artwork ?? view.artwork,
    pins = preview?.pin_rows ?? view.pins,
    strokes = preview?.strokes ?? view.strokes;
  renderSymbol(group, {
    target: { kind: 'symbol-draft', id: 'body' },
    view: '',
    label: view.name,
    shape: 'symbol',
    points: [[0, 0]],
    colour: 'var(--text)',
    width: 0.25,
    text_height: 2.5,
    font: 'sans-serif',
    symbol: {
      strokes: strokes.map((p) => p.map(([x, y]) => [Number(x) / 1000, Number(y) / 1000])),
      artwork,
      text_colour: 'var(--text)',
    },
  });
  group.querySelector('.symbol-bounds')?.setAttribute('pointer-events', 'none');
  svg.append(group);
  renderSymbolPins(
    svg,
    pins.map((p) => ({
      ...p,
      position: [Number(p.position[0]) / 1000, Number(p.position[1]) / 1000],
    })),
    selection.filter((s) => s.kind === 'pin').map((s) => s.id!),
    true,
  );
  geometry.decorate(svg, { ...view, artwork, strokes, pins }, selection);
  const origin = document.createElementNS(ns, 'g');
  origin.dataset.symbolOrigin = 'true';
  origin.setAttribute('pointer-events', 'none');
  for (const d of ['M -1 0 H 1', 'M 0 -1 V 1']) {
    const axis = document.createElementNS(ns, 'path');
    axis.setAttribute('d', d);
    axis.setAttribute('stroke', 'var(--symbol-wiring-grid)');
    axis.setAttribute('stroke-width', '1');
    axis.setAttribute('vector-effect', 'non-scaling-stroke');
    origin.append(axis);
  }
  svg.append(origin);
}
