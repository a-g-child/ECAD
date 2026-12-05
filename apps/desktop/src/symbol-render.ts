import { linePattern } from './shared/drawing/line-pattern';
import { pinMarker, pinLabelOffset } from './symbol-pin-render';
import type { SymbolPin } from './bridge/types';
/** Saved body strokes and live designation share the common text appearance contract. */
import { renderSymbolArtwork } from './symbol-artwork-render';
import type { SceneRow } from './bridge/types';
import { renderText } from './text';
import { textAppearance, textAnchorBaseline } from './text-appearance';
const make = (tag: string, attrs: Record<string, string | number>) => {
  const node = document.createElementNS('http://www.w3.org/2000/svg', tag);
  for (const [key, value] of Object.entries(attrs)) node.setAttribute(key, String(value));
  return node;
};
export function renderSymbol(group: SVGGElement, row: SceneRow, caption = true) {
  const [x, y] = row.points[0];
  if (row.symbol!.cable_attachment)
    group.append(
      make('circle', {
        cx: x,
        cy: y,
        r: 0.8,
        fill: 'white',
        stroke: row.colour,
        'stroke-width': row.width,
        class: 'cable-attachment',
      }),
    );
  const strokes = row.symbol!.strokes;
  if (row.symbol!.artwork)
    renderSymbolArtwork(group, row.symbol!.artwork, x, y, row.colour, row.width, row.line_pattern);
  for (const points of row.symbol!.artwork ? (row.symbol!.leads ?? []) : strokes) {
    const pattern = linePattern(row.symbol!.artwork ? 'solid' : row.line_pattern, row.width);
    if (row.symbol!.artwork || !row.line_pattern || row.line_pattern === 'solid')
      pattern['stroke-linecap'] = 'square';
    group.append(
      make('polyline', {
        points: points.map(([px, py]) => `${x + px},${y + py}`).join(' '),
        fill: 'none',
        stroke: row.colour,
        'stroke-width': row.width,
        'stroke-linejoin': 'round',
        ...pattern,
        class: 'symbol-stroke',
      }),
    );
  }
  const all = [
    ...strokes.flat(),
    ...(row.symbol!.artwork ?? []).flatMap((a) =>
      a.shape.kind === 'path'
        ? a.shape.points.map((p) => p.map((v) => Number(v) / 1000))
        : a.shape.kind === 'ellipse'
          ? [a.shape.a.map((v) => Number(v) / 1000), a.shape.b.map((v) => Number(v) / 1000)]
          : [a.shape.anchor.map((v) => Number(v) / 1000)],
    ),
  ];
  if (!all.length) all.push([0, 0]);
  const left = x + Math.min(...all.map((p) => p[0]));
  const top = y + Math.min(...all.map((p) => p[1]));
  const right = x + Math.max(...all.map((p) => p[0]));
  const bottom = y + Math.max(...all.map((p) => p[1]));
  group.append(
    make('rect', {
      x: left,
      y: top,
      width: right - left,
      height: bottom - top,
      fill: 'transparent',
      stroke: 'none',
      class: 'ink symbol-bounds',
    }),
  );
  if (!caption) return;
  const appearance = textAppearance(
    row.text_format,
    row.font,
    row.text_height,
    row.symbol!.text_colour,
  );
  const baseline = textAnchorBaseline(
    row.label,
    y - row.text_height * 2,
    row.text_height,
    row.text_format?.vertical,
  );
  const text = make('text', {
    ...appearance.attrs,
    x,
    y: baseline,
    'font-size': appearance.size,
    class: 'symbol-designation',
  });
  renderText(text, row.label, x, baseline, row.text_height);
  group.append(text);
}

/** Definition-local pin markers shared by the editor and saved-body chooser; positions are mm. */
export function renderSymbolPins(
  group: SVGElement,
  pins: {
    id: string;
    label: string;
    position: [number, number];
    facing?: SymbolPin['facing'];
    lead_length?: string;
    marker?: SymbolPin['marker'];
    label_offset?: [string, string];
  }[],
  selected?: string | string[],
  editableLabels = false,
) {
  // Draw identifiers above every contact so a neighbouring marker cannot intercept a label drag.
  const labels = document.createDocumentFragment();
  for (const pin of pins) {
    const [x, y] = pin.position;
    const length = Number(pin.lead_length ?? 0) / 1000;
    const direction =
      pin.facing === 'left'
        ? [-1, 0]
        : pin.facing === 'up'
          ? [0, -1]
          : pin.facing === 'down'
            ? [0, 1]
            : [1, 0];
    const contact = editableLabels ? 'var(--symbol-contact)' : '#343c43';
    if (length)
      group.append(
        make('line', {
          x1: x,
          y1: y,
          x2: x + direction[0] * length,
          y2: y + direction[1] * length,
          stroke: contact,
          'stroke-width': 0.25,
          'pointer-events': 'none',
        }),
      );
    const marker = pinMarker(x, y, 1, pin);
    for (const [key, value] of Object.entries({
      'stroke-width': 0.25,
      fill: editableLabels ? 'var(--symbol-contact-fill)' : 'white',
      stroke: (Array.isArray(selected) ? selected.includes(pin.id) : selected === pin.id)
        ? editableLabels
          ? 'var(--symbol-selected)'
          : '#d98232'
        : contact,
    }))
      marker.setAttribute(key, String(value));
    marker.dataset.pin = pin.id;
    group.append(marker);
    const [labelX, labelY] = pinLabelOffset(pin);
    const label = make('text', {
      ...textAppearance(
        { horizontal: 'center' },
        'sans-serif',
        2,
        editableLabels ? 'var(--text)' : '#343c43',
      ).attrs,
      'font-size': 2,
      x: x + labelX,
      y: y + labelY,
      'pointer-events': editableLabels ? 'auto' : 'none',
    });
    if (editableLabels) {
      label.dataset.pinLabel = pin.id;
      label.style.cursor = 'move';
    }
    renderText(label, pin.label, x + labelX, y + labelY, 2);
    if (editableLabels) label.setAttribute('aria-label', `Move identifier ${pin.label}`);
    labels.append(label);
  }
  group.append(labels);
}
