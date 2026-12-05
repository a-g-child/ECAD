import { rectangleCorners } from '../../shared/controls/rectangle-corners';
/** Definition and selected-geometry fields use shared content, units and inspector sections. */
import { lineStyle } from '../../shared/controls/line-style';
import { FontPalette } from '../../shared/controls/font-palette';
import type { FontProperties } from '../../shared/text/font-properties';
import type { SymbolArtwork } from '../../bridge/types';
import { artworkFor } from './symbol-geometry';
import type { SymbolEditorRow } from '../../bridge/types';
import type { SymbolSelection } from './symbol-geometry';
import type { PropertySections } from '../../shared/controls/property-sections';
import { commandButton, element } from '../../shared/controls/ui';
import { TextContentEditor } from '../../shared/text/text-content';
import { dimension, readDimension } from '../../shared/controls/dimensions';
import { vertexSelection } from '../../shared/drawing/vertex-selection';
import { ellipseGeometry, pathGeometry } from '../../shared/controls/path-geometry';
export interface SymbolFields {
  name: HTMLTextAreaElement;
  connectionMode?: HTMLSelectElement;
  contactCount?: HTMLInputElement;
  label?: HTMLTextAreaElement;
  x?: HTMLInputElement;
  y?: HTMLInputElement;
  facing?: HTMLSelectElement;
  lead?: HTMLInputElement;
  marker?: HTMLSelectElement;
  labelX?: HTMLInputElement;
  labelY?: HTMLInputElement;
  artwork?: () => SymbolArtwork;
}
export function renderSymbolProperties(
  host: HTMLElement,
  svg: SVGSVGElement,
  view: SymbolEditorRow,
  selected: SymbolSelection | null,
  sections: PropertySections,
  actions: { remove: () => void; apply: () => void; revert: () => void },
): SymbolFields {
  const vertices = vertexSelection(svg).inspect(
    selected?.kind === 'path' ? artworkFor(view, selected)?.id : undefined,
  );
  host.replaceChildren();
  const group = sections.section('symbol-definition', 'Definition');
  const name = new TextContentEditor([{ kind: 'literal', value: view.name }], () => {}, {
    literal: true,
    label: 'Symbol name',
    rows: 2,
    className: 'property-input',
  }).textarea;
  const field = (body: HTMLElement, caption: string, input: HTMLElement) => {
    const label = element('label', 'property-row');
    label.append(element('span', 'property-label', caption), input);
    body.append(label);
  };
  field(group.body, 'Name', name);
  host.append(group.root);
  const fields: SymbolFields = { name };
  if (view.connector_contacts) {
    const mode = element('select', 'property-input');
    mode.setAttribute('aria-label', 'Symbol connections');
    mode.append(
      new Option('Single cable attachment', 'cable'),
      new Option('Individual terminals', 'detailed'),
    );
    const count = element('input', 'property-input');
    count.type = 'number';
    count.min = '1';
    count.max = '256';
    count.value = String(view.connector_contacts);
    count.setAttribute('aria-label', 'Connector contact count');
    mode.onchange = () => {
      count.disabled = mode.value !== 'cable';
    };
    field(group.body, 'Connections', mode);
    field(group.body, 'Contacts', count);
    fields.connectionMode = mode;
    fields.contactCount = count;
  }
  group.body.append(
    element(
      'p',
      'inspector-note',
      'A symbol with one pin can be used for either Wire or Cable on the drawing. Assign its detailed connector on the sheet.',
    ),
  );
  if (selected?.kind === 'pin') {
    const id = selected.id,
      pin = view.pins.find((p) => p.id === id)!;
    const geometry = sections.section('symbol-pin', `Pin ${pin.label}`);
    geometry.body.dataset.propertyComposite = 'pin';
    const label = new TextContentEditor([{ kind: 'literal', value: pin.label }], () => {}, {
      literal: true,
      label: 'Pin label',
      rows: 1,
      className: 'property-input',
    }).textarea;
    field(geometry.body, 'Label', label);
    fields.label = label;
    const x = element('input', 'property-input'),
      y = element('input', 'property-input');
    x.value = pin.position[0];
    y.value = pin.position[1];
    dimension(x, 'Pin X (µm)');
    dimension(y, 'Pin Y (µm)');
    field(geometry.body, 'X', x);
    field(geometry.body, 'Y', y);
    geometry.body.append(
      element(
        'p',
        'inspector-note',
        'Pin identity is retained. Labels identify definition pins; placed numbers come from the mapped real terminal.',
      ),
    );
    fields.x = x;
    fields.y = y;
    const facing = element('select', 'property-input');
    facing.setAttribute('aria-label', 'Pin facing');
    for (const direction of ['right', 'down', 'left', 'up']) {
      const o = element('option', '', direction);
      o.value = direction;
      facing.append(o);
    }
    facing.value = pin.facing ?? 'right';
    const lead = element('input', 'property-input');
    lead.value = pin.lead_length ?? '0';
    dimension(lead, 'Pin lead length (µm)');
    field(geometry.body, 'Facing into body', facing);
    field(geometry.body, 'Lead length', lead);
    fields.facing = facing;
    fields.lead = lead;
    const marker = element('select', 'property-input');
    marker.setAttribute('aria-label', 'Connector style');
    for (const shape of ['circle', 'square', 'triangle', 'pill']) {
      const option = element('option', '', shape[0].toUpperCase() + shape.slice(1));
      option.value = shape;
      marker.append(option);
    }
    marker.value = pin.marker ?? 'circle';
    field(geometry.body, 'Connector style', marker);
    fields.marker = marker;
    const labelX = element('input', 'property-input'),
      labelY = element('input', 'property-input');
    labelX.value = pin.label_offset?.[0] ?? '0';
    labelY.value = pin.label_offset?.[1] ?? '6000';
    dimension(labelX, 'Identifier offset X (µm)');
    dimension(labelY, 'Identifier offset Y (µm)');
    field(geometry.body, 'Identifier offset X', labelX);
    field(geometry.body, 'Identifier offset Y', labelY);
    fields.labelX = labelX;
    fields.labelY = labelY;
    geometry.body.append(
      element(
        'p',
        'inspector-note',
        'Drag the identifier text to move it independently. Grid snapping applies to pointer edits; Alt bypasses it.',
      ),
    );

    host.append(geometry.root);
  } else if (selected?.kind === 'path') {
    const item = artworkFor(view, selected)!;
    const editor = pathGeometry(view.strokes[selected.index], vertices);
    const geometry = sections.section('symbol-path', editor.title);
    const corners = rectangleCorners(view.strokes[selected.index], item.corner_radii);
    geometry.body.append(editor.root);
    if (corners) geometry.body.append(corners.root);
    fields.artwork = () => {
      const points = editor.read();
      return { ...item, corner_radii: corners?.read(points), shape: { kind: 'path', points } };
    };
    const remove = commandButton('Remove path', 'delete');
    remove.addEventListener('click', () => actions.remove());
    geometry.body.append(remove);
    host.append(geometry.root);
  }
  if (selected?.kind === 'artwork') {
    const item = artworkFor(view, selected)!;
    const a = structuredClone(item);
    const geometry = sections.section('symbol-artwork', 'Geometry');
    const coordinate = (label: string, value: string) => {
      const input = element('input', 'property-input');
      input.value = value;
      dimension(input, label);
      field(geometry.body, label, input);
      return input;
    };
    if (a.shape.kind === 'ellipse') {
      const editor = ellipseGeometry(a.shape.a, a.shape.b);
      geometry.body.append(editor.root);
      fields.artwork = () => {
        const [first, second] = editor.read();
        return { ...a, shape: { kind: 'ellipse', a: first, b: second } };
      };
    } else if (a.shape.kind === 'text') {
      const s = a.shape;
      const content = new TextContentEditor([{ kind: 'literal', value: s.content }], () => {}, {
        literal: true,
        label: 'Symbol text',
        rows: 3,
        className: 'property-input',
      }).textarea;
      const contents = sections.section('symbol-text-content', 'Content');
      contents.body.append(content);
      host.append(contents.root);
      const x = coordinate('Text X (µm)', s.anchor[0]),
        y = coordinate('Text Y (µm)', s.anchor[1]);
      const style: FontProperties = {
        font: s.font,
        height: s.height,
        colour: '#' + s.colour.map((v) => v.toString(16).padStart(2, '0')).join(''),
        bold: s.format.bold ?? null,
        italic: s.format.italic ?? null,
        horizontal: s.format.horizontal ?? null,
        vertical: s.format.vertical ?? null,
      };
      const appearance = sections.section('symbol-text-appearance', 'Appearance');
      appearance.body.append(
        new FontPalette(
          [style],
          'Symbol text',
          () => host.dispatchEvent(new Event('input', { bubbles: true })),
          () => actions.apply(),
          { defaults: [] },
        ).root,
      );
      host.append(appearance.root);
      fields.artwork = () => {
        const colour = String(style.colour);
        if (!/^#[0-9a-f]{6}$/i.test(colour)) throw new Error('Use a six-digit RGB colour');
        return {
          ...a,
          shape: {
            kind: 'text',
            anchor: [readDimension(x), readDimension(y)],
            content: content.value,
            font: String(style.font),
            height: String(style.height),
            colour: [1, 3, 5].map((i) => parseInt(colour.slice(i, i + 2), 16)),
            format: {
              bold: style.bold,
              italic: style.italic,
              horizontal: style.horizontal,
              vertical: style.vertical,
            },
          },
        };
      };
    }
    host.append(geometry.root);
  }
  const buttons = element('div', 'settings-actions');
  const revert = commandButton('Revert fields', 'undo', 'Revert');
  revert.addEventListener('click', () => actions.revert());
  const apply = commandButton('Apply symbol properties', 'save', 'Apply');
  apply.addEventListener('click', () => actions.apply());
  buttons.append(revert, apply);
  host.append(buttons);
  const artwork = selected ? artworkFor(view, selected) : undefined;
  if (artwork && artwork.shape.kind !== 'text' && fields.artwork) {
    const read = fields.artwork;
    let pattern = artwork.line_pattern;
    const appearance = sections.section('symbol-line-appearance', 'Appearance');
    field(
      appearance.body,
      'Line style',
      lineStyle(
        pattern,
        (value) => {
          pattern = value;
        },
        () => {
          pattern = undefined;
        },
      ),
    );
    fields.artwork = () => ({ ...read(), line_pattern: pattern });
    host.append(appearance.root);
  }
  return fields;
}
