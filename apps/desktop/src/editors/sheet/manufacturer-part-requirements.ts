/** Generic real-device requirements; choosing a part never supplies these values. */
import { element } from '../../shared/controls/ui';
import {
  field,
  options,
  roles,
  kinds,
  exact,
  optional,
  PartInterfaceFields,
} from './manufacturer-part-fields';
import type {
  PartDevice,
  DevicePartState,
  PartRequirement,
} from '../../bridge/manufacturer-part-types';
export class ManufacturerRequirements {
  readonly root = element('fieldset', 'settings-form');
  private kind = element('select', 'property-input');
  private connector: PartInterfaceFields;
  private terminals = element('div', 'settings-form');
  private readers: (() => PartRequirement | null)[] = [];
  constructor(private changed: () => void) {
    this.root.append(element('legend', '', 'Device requirements'));
    options(this.kind, [{ id: '', label: 'Unknown' }, ...kinds]);
    field(this.root, 'Required part classification', this.kind);
    this.kind.onchange = changed;
    this.connector = new PartInterfaceFields('Required', changed);
    this.root.append(this.connector.root, this.terminals);
  }
  bind(d: PartDevice, state: DevicePartState) {
    this.root.disabled = !d.editable;
    this.kind.value = state.requirements.kind ?? '';
    this.connector.bind(state.requirements.interface);
    this.terminals.replaceChildren();
    this.readers = [];
    for (const [id, name] of d.terminals) {
      const old = state.requirements.terminals.find((t) => t.terminal === id);
      const row = element('fieldset', 'settings-form');
      row.append(element('legend', '', `Real terminal ${name}`));
      const role = element('select', 'property-input');
      options(role, [{ id: '', label: 'Unknown' }, ...roles], old?.role ?? '');
      field(row, `Terminal ${name} required role`, role);
      role.onchange = this.changed;
      const voltage = exact(
          row,
          `Terminal ${name} required voltage (mV)`,
          old?.voltage_mv ?? null,
          this.changed,
        ),
        current = exact(
          row,
          `Terminal ${name} required current (mA)`,
          old?.current_ma ?? null,
          this.changed,
        );
      this.readers.push(() => {
        const r = {
          terminal: id,
          role: role.value || null,
          voltage_mv: optional(voltage),
          current_ma: optional(current),
        };
        return old || r.role !== null || r.voltage_mv !== null || r.current_ma !== null ? r : null;
      });
      this.terminals.append(row);
    }
  }
  value(): DevicePartState['requirements'] {
    return {
      kind: this.kind.value || null,
      interface: this.connector.value(),
      terminals: this.readers.map((r) => r()).filter((r): r is PartRequirement => r !== null),
    };
  }
}
