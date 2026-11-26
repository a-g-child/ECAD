/** Independent real-core requirements; area, attachments and actual construction remain read-only. */
import { element } from '../../shared/controls/ui';
import { field, options, roles, exact, optional } from './manufacturer-part-fields';
import type {
  CablePartTarget,
  CablePartState,
  CableCoreRequirement,
} from '../../bridge/cable-part-types';
export class CablePartRequirements {
  readonly root = element('fieldset', 'settings-form');
  private cores = element('div', 'settings-form');
  private actual = element('details', 'settings-form');
  private readers: (() => CableCoreRequirement | null)[] = [];
  constructor(private changed: () => void) {
    this.root.append(element('legend', '', 'Real cable requirements'), this.cores, this.actual);
  }
  bind(c: CablePartTarget, state: CablePartState) {
    this.root.disabled = !c.editable;
    this.cores.replaceChildren();
    this.actual.replaceChildren(element('summary', '', 'Actual cable construction'));
    for (const line of c.construction) this.actual.append(element('p', 'settings-note', line));
    if (!c.construction.length)
      this.actual.append(element('p', 'settings-note', 'No actual pair, screen or bond records.'));
    this.readers = [];
    for (const core of c.cores) {
      const old = state.requirements.find((r) => r.conductor === core.id),
        row = element('fieldset', 'settings-form');
      row.append(
        element('legend', '', `Real core ${core.label}`),
        element(
          'p',
          'settings-note',
          `A: ${core.end_a} → B: ${core.end_b}${core.spare ? ' · spare, free at both ends' : ''} · wire number: ${core.wire_number ?? 'unspecified'} · physical mark: ${core.core_mark ?? 'unspecified'} · colours: ${core.colours?.join(' / ') ?? 'unspecified'} · actual area: ${core.nominal_area_mm2 ?? 'unknown'} mm²`,
        ),
      );
      const role = element('select', 'property-input');
      options(role, [{ id: '', label: 'Unknown' }, ...roles], old?.role ?? '');
      field(row, `Core ${core.label} required role`, role);
      role.onchange = this.changed;
      const voltage = exact(
          row,
          `Core ${core.label} required voltage (mV)`,
          old?.voltage_mv ?? null,
          this.changed,
        ),
        current = exact(
          row,
          `Core ${core.label} required current (mA)`,
          old?.current_ma ?? null,
          this.changed,
        );
      this.readers.push(() => {
        const r = {
          conductor: core.id,
          role: role.value || null,
          voltage_mv: optional(voltage),
          current_ma: optional(current),
        };
        return old || r.role !== null || r.voltage_mv !== null || r.current_ma !== null ? r : null;
      });
      this.cores.append(row);
    }
    if (!c.cores.length)
      this.cores.append(
        element(
          'p',
          'settings-note',
          'Empty cable. Create any required real cores through the cable workflow before selecting a part.',
        ),
      );
  }
  value(): CablePartState['requirements'] {
    return this.readers.map((r) => r()).filter((r): r is CableCoreRequirement => r !== null);
  }
}
