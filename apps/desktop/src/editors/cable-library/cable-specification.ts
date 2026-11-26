import { gauges, nearestGauge } from '../../shared/conductor-gauges';
/** Catalogue field presentation, nominal gauge conversion and bounded reference lookup. */
import { propertySection } from '../../shared/controls/property-sections';
import { commandButton, element } from '../../shared/controls/ui';
import { classColour, classColours, setClassColour } from '../../shared/cable-class-colours';
function labelled(label: string, control: HTMLElement) {
  control.setAttribute('aria-label', label);
  const field = element('label', 'settings-field');
  field.append(element('span', '', label), control);
  return field;
}
// Schneider Electrical Installation Guide, Fig G20, copper, column B2 (IEC 60364-5-52 B.52.4).
const referenceCurrent = new Map<string, { pvc: number; thermoset: number }>([
  ['1.5', { pvc: 15, thermoset: 19.5 }],
  ['2.5', { pvc: 20, thermoset: 26 }],
  ['4', { pvc: 27, thermoset: 35 }],
  ['6', { pvc: 34, thermoset: 44 }],
  ['10', { pvc: 46, thermoset: 60 }],
  ['16', { pvc: 62, thermoset: 80 }],
]);
export class CableSpecificationFields {
  readonly construction = propertySection('Construction and ratings');
  readonly mechanical = propertySection('Mechanical');
  readonly signal = propertySection('Signal performance');
  readonly appearance = propertySection('Schematic appearance');
  readonly assembly = propertySection('Factory terminations');
  private inputs = new Map<string, HTMLInputElement>();
  private awg = element('select', 'property-input');
  private reference = element('input');
  private result = element('output', 'settings-note');
  private picker = element('input');
  private swatch = element('span', 'cable-class-swatch');
  constructor(
    private changed: () => void,
    private cores: HTMLInputElement,
    report: (message: string) => void,
  ) {
    this.field(this.construction, 'fire_rating', 'Fire classification', [
      'CPR Eca',
      'CPR Dca',
      'CPR Cca',
      'CPR B2ca',
      'CMP',
      'CMR',
    ]);
    this.field(this.construction, 'insulation', 'Insulation material', [
      'PVC',
      'XLPE',
      'EPR',
      'PE',
      'PTFE',
      'Silicone',
    ]);
    this.field(this.construction, 'material', 'Conductor material', [
      'Copper',
      'Aluminium',
      'Tinned copper',
    ]);
    const sizes = element('div', 'cable-size-fields');
    const area = this.field(sizes, 'area_mm2', 'Area per core (mm²)');
    area.inputMode = 'decimal';
    const unknown = element('option', '', '—');
    unknown.value = '';
    this.awg.append(unknown);
    for (const g of gauges) this.awg.append(element('option', '', g.name));
    this.awg.addEventListener('change', () => {
      area.value = gauges.find((g) => g.name === this.awg.value)?.area.toString() ?? '';
      this.refresh();
      changed();
    });
    sizes.append(labelled('Nearest AWG', this.awg));
    this.construction.append(sizes);
    this.reference.type = 'checkbox';
    this.reference.addEventListener('change', () => this.refresh());
    this.result.setAttribute('aria-live', 'polite');
    this.construction.append(labelled('Show B2 reference current', this.reference), this.result);
    for (const [key, label] of [
      ['outer_diameter_mm', 'Outer diameter (mm)'],
      ['installation_bend_radius_mm', 'Minimum installation bend radius (mm)'],
      ['flex_bend_radius_mm', 'Minimum continuous-flex bend radius (mm)'],
    ])
      this.field(this.mechanical, key, label).inputMode = 'decimal';
    for (const [key, label] of [
      ['impedance_ohm', 'Characteristic impedance (Ω)'],
      ['attenuation_db_per_100m', 'Attenuation (dB/100 m)'],
      ['attenuation_frequency_mhz', 'Measurement frequency (MHz)'],
    ])
      this.field(this.signal, key, label).inputMode = 'decimal';
    this.field(this.appearance, 'class', 'Cable class', [...classColours.keys()]);
    this.picker.type = 'color';
    const reset = commandButton('Reset class colour', 'undo');
    const updateColour = (colour: string | null) => {
      const name = this.inputs.get('class')!.value.trim();
      if (!name) {
        report('Choose a cable class first.');
        return;
      }
      try {
        setClassColour(name, colour);
        this.refresh();
      } catch {
        report('Could not save the workspace class colour.');
        this.refresh();
      }
    };
    this.picker.onchange = () => updateColour(this.picker.value);
    reset.onclick = () => updateColour(null);
    this.appearance.append(labelled('Class colour (workspace)', this.picker), reset, this.swatch);
    this.field(this.assembly, 'end_a', 'Factory end A', [
      'Bare',
      'Ferrule',
      'BNC plug',
      'RJ45 plug',
    ]);
    this.field(this.assembly, 'end_b', 'Factory end B', [
      'Bare',
      'Ferrule',
      'BNC plug',
      'RJ45 plug',
    ]);
    cores.addEventListener('input', () => this.refresh());
  }
  private field(host: HTMLElement, key: string, label: string, choices: string[] = []) {
    const input = element('input', 'property-input');
    this.inputs.set(key, input);
    host.append(labelled(label, input));
    if (choices.length) {
      const list = element('datalist');
      list.id = 'cable-spec-' + key;
      for (const choice of choices) {
        const o = element('option');
        o.value = choice;
        list.append(o);
      }
      input.setAttribute('list', list.id);
      host.append(list);
    }
    input.addEventListener('input', () => {
      this.refresh();
      this.changed();
    });
    return input;
  }
  bind(fields: Record<string, string>) {
    for (const [key, input] of this.inputs) input.value = fields[key] ?? '';
    this.reference.checked = false;
    this.refresh();
  }
  value() {
    return Object.fromEntries(
      [...this.inputs].filter(([, i]) => i.value.trim()).map(([k, i]) => [k, i.value.trim()]),
    );
  }
  private refresh() {
    const get = (key: string) => this.inputs.get(key)!.value.trim();
    const raw = get('area_mm2');
    const valid = /^\d+(\.\d{1,6})?$/.test(raw);
    const area = valid ? Number(raw) : 0;
    const nearest = nearestGauge(area);
    this.awg.value = nearest?.name ?? '';
    const colour = classColour(get('class'));
    this.swatch.style.color = colour ?? 'currentColor';
    this.picker.value = colour ?? '#000000';
    this.swatch.textContent = get('class') ? '━━  Cable overview' : '';
    this.result.hidden = !this.reference.checked;
    if (!this.reference.checked) return;
    const insulation = get('insulation').toUpperCase();
    const thermoset = insulation === 'XLPE' || insulation === 'EPR';
    const count = Number(this.cores.value);
    const row =
      valid &&
      get('material').toLowerCase() === 'copper' &&
      Number.isInteger(count) &&
      count >= 3 &&
      count <= 128
        ? referenceCurrent.get(String(area))
        : undefined;
    const amps = thermoset ? row?.thermoset : insulation === 'PVC' ? row?.pvc : undefined;
    const conditions =
      'One ungrouped copper multicore cable in conduit on a wall (B2), three loaded conductors, ambient air at 30 °C. ' +
      (thermoset ? 'XLPE/EPR conductor limit 90 °C.' : 'PVC conductor limit 70 °C.');
    this.result.textContent =
      (amps
        ? amps + ' A per loaded conductor under reference conditions. '
        : 'No tabulated match. Supported nominal areas: 1.5, 2.5, 4, 6, 10 and 16 mm². ') +
      conditions +
      ' Check the actual installation, derating and manufacturer limits. IEC 60364-5-52, tables B.52.4 and B.52.5.';
  }
}
