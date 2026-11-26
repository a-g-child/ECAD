/** Presentation and explicit real-terminal maps; derived engineering values have no editable inputs. */
import type { ConnectionLabel, LabelReview } from '../../bridge/connection-label-types';
import { element } from '../../shared/controls/ui';
import { dimension, readDimension, writeDimension } from '../../shared/controls/dimensions';
import { FontPalette } from '../../shared/controls/font-palette';
import { appearanceControl } from '../../shared/controls/appearance-controls';
import { field, options } from './connector-profile-controls';
export class ConnectionLabelControls {
  readonly root = element('section', 'settings-form');
  private sheet = element('select', 'property-input');
  private device = element('select', 'property-input');
  private profile = element('select', 'property-input');
  private face = element('select', 'property-input');
  private rotation = element('select', 'property-input');
  private scale = element('input', 'property-input');
  private composition = element('select', 'property-input');
  private x = dimension(element('input', 'property-input'), 'Label X (µm)');
  private y = dimension(element('input', 'property-input'), 'Label Y (µm)');
  private mappings = element('div', 'settings-form');
  private styles = element('div', 'settings-form');
  private strokeWidth: HTMLInputElement | HTMLTextAreaElement | null = null;
  private data: ConnectionLabel | null = null;
  private row: LabelReview | null = null;
  private maps: [string, HTMLSelectElement][] = [];
  constructor(private changed: () => void) {
    for (const [name, input] of [
      ['Label sheet', this.sheet],
      ['Label device', this.device],
      ['Label profile', this.profile],
      ['Label face', this.face],
      ['Face rotation', this.rotation],
      ['Face scale (%)', this.scale],
      ['Label composition', this.composition],
      ['Label X (µm)', this.x],
      ['Label Y (µm)', this.y],
    ] as const)
      field(this.root, name, input);
    options(
      this.face,
      [
        { id: 'reference', label: 'Reference face' },
        { id: 'opposite', label: 'Explicit opposite face' },
      ],
      'reference',
    );
    options(
      this.rotation,
      ['0', '1', '2', '3'].map((id) => ({ id, label: `${Number(id) * 90}° clockwise` })),
      '0',
    );
    options(
      this.composition,
      ['face', 'table', 'combined'].map((id) => ({ id, label: id })),
      'combined',
    );
    this.root.append(this.mappings, this.styles);
    for (const input of [this.device, this.profile])
      input.onchange = () => {
        this.data!.mapping = [];
        this.map();
      };
    this.root.addEventListener('input', () => this.changed());
    this.root.addEventListener('change', () => this.changed());
  }
  bind(row: LabelReview, source?: ConnectionLabel) {
    this.row = row;
    this.data = source
      ? structuredClone(source)
      : {
          id: row.new_label,
          sheet: row.selected_sheet ?? row.sheets[0]?.id ?? '',
          device: row.selected_device ?? row.devices[0]?.id ?? '',
          profile: row.profiles[0]?.key ?? '',
          mapping: [],
          origin: ['30000', '40000'],
          face: 'reference',
          quarter_turns: '0',
          scale_percent: '100',
          composition: 'combined',
          appearance: structuredClone(row.stroke_preset),
          text_appearance: structuredClone(row.text_preset),
        };
    const l = this.data;
    options(this.sheet, row.sheets, l.sheet);
    options(
      this.device,
      row.devices.map((d) => ({ id: d.id, label: `${d.label} · ${d.id}` })),
      l.device,
    );
    options(
      this.profile,
      row.profiles.map((p) => ({ id: p.key, label: `${p.name} · ${p.key}` })),
      l.profile,
    );
    this.face.value = l.face;
    this.rotation.value = l.quarter_turns;
    this.scale.value = l.scale_percent;
    this.composition.value = l.composition;
    writeDimension(this.x, l.origin[0]);
    writeDimension(this.y, l.origin[1]);
    this.map();
    this.style();
  }
  private map() {
    this.mappings.replaceChildren();
    this.maps = [];
    const p = this.row?.profiles.find((p) => p.key === this.profile.value);
    const d = this.row?.devices.find((d) => d.id === this.device.value);
    this.face.options[1].disabled = !p?.opposite;
    if (!p?.opposite) this.face.value = 'reference';
    for (const c of [...(p?.contacts ?? [])].sort(
      (a, b) =>
        new Intl.Collator('en', { numeric: true }).compare(a.identifier, b.identifier) ||
        a.id.localeCompare(b.id),
    )) {
      const select = element('select', 'property-input');
      options(
        select,
        [
          { id: '', label: 'Unmapped contact' },
          ...(d?.terminals.map((t) => ({ id: t.id, label: `${d.label}:${t.label} · ${t.id}` })) ??
            []),
        ],
        this.data?.mapping.find(([id]) => id === c.id)?.[1] ?? '',
      );
      field(this.mappings, `Map contact ${c.identifier}`, select);
      this.maps.push([c.id, select]);
    }
  }
  private style() {
    this.styles.replaceChildren();
    if (!this.data || !this.row) return;
    for (const [title, a, role] of [
      ['Label text', this.data.text_appearance, 'text'],
      ['Label stroke', this.data.appearance, 'stroke'],
    ] as const) {
      const select = element('select', 'property-input');
      options(
        select,
        [
          { id: '', label: 'Project / view defaults' },
          ...this.row.styles.filter((s) => s[2] === role).map((s) => ({ id: s[0], label: s[1] })),
        ],
        a.style ?? '',
      );
      select.onchange = () => {
        a.style = select.value || null;
        this.changed();
      };
      field(this.styles, `${title} style`, select);
      if (role === 'text')
        this.styles.append(
          new FontPalette(
            [a],
            title,
            () => this.changed(),
            () => this.changed(),
          ).root,
        );
      else {
        const width = dimension(element('input', 'property-input'), 'Label stroke width (µm)');
        if (a.stroke_width) writeDimension(width, a.stroke_width);
        field(this.styles, 'Label stroke width (blank inherits)', width);
        this.strokeWidth = width;
        const colour = element('input', 'property-input');
        colour.value = a.colour ?? '';
        colour.oninput = () => {
          a.colour = colour.value || null;
        };
        field(
          this.styles,
          'Label stroke colour (blank inherits)',
          appearanceControl(colour, 'colour', () => {
            a.colour = colour.value || null;
            this.changed();
          }),
        );
      }
    }
  }
  value(): ConnectionLabel {
    if (this.strokeWidth)
      this.data!.appearance.stroke_width = this.strokeWidth.value
        ? readDimension(this.strokeWidth)
        : null;
    return {
      ...this.data!,
      sheet: this.sheet.value,
      device: this.device.value,
      profile: this.profile.value,
      mapping: this.maps.map(([id, input]) => [id, input.value || null]),
      origin: [readDimension(this.x), readDimension(this.y)],
      face: this.face.value,
      quarter_turns: this.rotation.value,
      scale_percent: this.scale.value,
      composition: this.composition.value,
    };
  }
}
