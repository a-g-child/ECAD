/** Connector geometry shared by symbol editing, catalogue previews, paper and live drawing anchors. */
import type { SceneRow, SymbolPin } from './bridge/types';
import { renderText } from './text';
import { textAppearance, textAnchorBaseline } from './text-appearance';
const ns = 'http://www.w3.org/2000/svg';
const make = (tag: string, attrs: Record<string, string | number>) => {
  const n = document.createElementNS(ns, tag);
  for (const [key, value] of Object.entries(attrs)) n.setAttribute(key, String(value));
  return n;
};
export function pinMarker(
  x: number,
  y: number,
  radius: number,
  pin?: Pick<SymbolPin, 'marker' | 'facing'>,
) {
  const r = radius;
  let marker: SVGElement;
  if (pin?.marker === 'square')
    marker = make('rect', { x: x - r, y: y - r, width: r * 2, height: r * 2 });
  else if (pin?.marker === 'pill') {
    const vertical = pin.facing === 'up' || pin.facing === 'down';
    const width = r * (vertical ? 2 : 3),
      height = r * (vertical ? 3 : 2);
    marker = make('rect', { x: x - width / 2, y: y - height / 2, width, height, rx: r, ry: r });
  } else if (pin?.marker === 'triangle') {
    const [dx, dy] =
      pin.facing === 'left'
        ? [-1, 0]
        : pin.facing === 'up'
          ? [0, -1]
          : pin.facing === 'down'
            ? [0, 1]
            : [1, 0];
    marker = make('polygon', {
      points: [
        [x + dx * r, y + dy * r],
        [x - dx * r - dy * r, y - dy * r + dx * r],
        [x - dx * r + dy * r, y - dy * r - dx * r],
      ]
        .map((p) => p.join(','))
        .join(' '),
    });
  } else marker = make('circle', { cx: x, cy: y, r });
  marker.dataset.pinMarker = pin?.marker ?? 'circle';
  return marker;
}
export function pinLabelOffset(pin?: Pick<SymbolPin, 'label_offset'>): [number, number] {
  return pin?.label_offset
    ? [Number(pin.label_offset[0]) / 1000, Number(pin.label_offset[1]) / 1000]
    : [0, 6];
}
export function junctionCaption(row: SceneRow) {
  const count = row.junction_attached_ends;
  const connections =
    count == null ? '' : ` · ${count} connected wire ${count === 1 ? 'end' : 'ends'}`;
  return `Junction · ${row.label}${connections}`;
}
/** Live terminal numbering and text attributes remain occurrence projections. */
export function renderTerminalAnchor(group: SVGElement, row: SceneRow, caption = true) {
  const [x, y] = row.points[0],
    [dx, dy] = pinLabelOffset(row.symbol_pin);
  const junction = row.shape === 'junction';
  const marker = pinMarker(x, y, junction ? 0.8 : 1.25, row.symbol_pin);
  for (const [key, value] of Object.entries({
    fill: junction ? row.colour : '#fff',
    stroke: row.colour,
    'stroke-width': 0.35,
    class: 'ink',
  }))
    marker.setAttribute(key, String(value));
  group.append(marker);
  if (row.terminal_unused) {
    const cross = make('path', {
      d: `M${x - 1.5},${y - 1.5} L${x + 1.5},${y + 1.5} M${x - 1.5},${y + 1.5} L${x + 1.5},${y - 1.5}`,
      stroke: row.colour,
      'stroke-width': 0.35,
      fill: 'none',
      class: 'terminal-unused',
    });
    cross.setAttribute('aria-label', `Contact ${row.label} intentionally unused`);
    group.append(cross);
  }
  if (junction) {
    marker.classList.add('junction-dot');
    marker.setAttribute('aria-label', junctionCaption(row));
    return;
  }
  if (!caption) return;
  const appearance = textAppearance(row.text_format, row.font, row.text_height, row.colour);
  const baseline = textAnchorBaseline(
    row.label,
    y + dy,
    row.text_height,
    row.text_format?.vertical,
  );
  const text = make('text', {
    ...appearance.attrs,
    x: x + dx,
    y: baseline,
    'text-anchor': row.text_format?.horizontal ? appearance.attrs['text-anchor'] : 'middle',
    'font-size': appearance.size,
    class: 'anchor-caption',
  });
  renderText(text, row.label, x + dx, baseline, row.text_height);
  group.append(text);
}
