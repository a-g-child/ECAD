/** Immutable cable declarations: independent physical core references and exact declared values. */
import { element } from '../../shared/controls/ui';
import { field, text, exact, optional, roles } from './manufacturer-part-fields';
import { CablePartConstruction } from './cable-part-construction';
import type { CableSource, CableSourceCore, CablePartReview } from '../../bridge/cable-part-types';
export class CablePartSource {
  readonly root = element('fieldset', 'settings-form');
  private fields = element('div', 'settings-form');
  private cores = element('div', 'settings-form');
  private add = element('button', 'plain', 'Add part core');
  private maker: HTMLInputElement;
  private code: HTMLInputElement;
  private description: HTMLInputElement;
  private source: HTMLInputElement;
  private groups: CablePartConstruction;
  private row: CablePartReview | null = null;
  private data: CableSource | null = null;
  private usedCores = new Set<string>();
  private readers: (() => CableSourceCore)[] = [];
  constructor(
    private changed: () => void,
    private coresChanged: () => void,
  ) {
    this.root.append(element('legend', '', 'Cable part declaration'));
    this.maker = text(this.fields, 'Cable manufacturer', '', changed);
    this.code = text(this.fields, 'Cable order code', '', changed);
    this.description = text(this.fields, 'Cable part description', '', changed);
    this.source = text(this.fields, 'Cable declaration source', '', changed);
    this.groups = new CablePartConstruction(changed);
    this.add.onclick = () => {
      if (!this.row || !this.data) return;
      const cores = this.value().cores;
      const id = this.row.new_cores.find((id) => !this.usedCores.has(id));
      if (!id) return;
      this.usedCores.add(id);
      cores.push({
        id,
        designation: '',
        roles: [],
        max_voltage_mv: null,
        max_current_ma: null,
        nominal_area_mm2: null,
      });
      this.renderCores(cores);
      this.coresChanged();
      this.changed();
    };
    this.root.append(this.fields, this.cores, this.add, this.groups.root);
  }
  bind(row: CablePartReview, part: CableSource, editable: boolean) {
    if (this.row?.review !== row.review) this.usedCores.clear();
    for (const c of part.cores) this.usedCores.add(c.id);
    for (const ids of [...(part.construction?.pairs ?? []), ...(part.construction?.screens ?? [])])
      for (const id of ids) this.usedCores.add(id);
    this.row = row;
    this.data = structuredClone(part);
    this.root.disabled = !editable;
    this.add.hidden = !editable;
    this.maker.value = part.manufacturer;
    this.code.value = part.order_code;
    this.description.value = part.description;
    this.source.value = part.source;
    this.groups.bind(part.construction, part.cores);
    this.renderCores(part.cores);
  }
  private renderCores(cores: CableSourceCore[]) {
    this.cores.replaceChildren();
    this.readers = [];
    cores.forEach((c, i) => {
      const row = element('fieldset', 'settings-form');
      row.append(element('legend', '', `Physical part core ${i + 1}`));
      const designation = text(row, `Part core ${i + 1} reference`, c.designation, () => {
        this.groups.refresh(this.value().cores);
        this.coresChanged();
        this.changed();
      });
      const checks = roles.map((r) => {
        const box = element('input');
        box.type = 'checkbox';
        box.checked = c.roles.includes(r.id);
        box.onchange = this.changed;
        field(row, `Part core ${i + 1} supports ${r.label}`, box);
        return { id: r.id, box };
      });
      const voltage = exact(
          row,
          `Part core ${i + 1} maximum voltage (mV)`,
          c.max_voltage_mv,
          this.changed,
        ),
        current = exact(
          row,
          `Part core ${i + 1} maximum current (mA)`,
          c.max_current_ma,
          this.changed,
        ),
        area = exact(
          row,
          `Part core ${i + 1} nominal area (mm²)`,
          c.nominal_area_mm2,
          this.changed,
        );
      area.inputMode = 'decimal';
      const remove = element('button', 'plain', `Remove part core ${i + 1}`);
      remove.onclick = () => {
        this.renderCores(this.value().cores.filter((p) => p.id !== c.id));
        this.coresChanged();
        this.changed();
      };
      row.append(remove);
      this.cores.append(row);
      this.readers.push(() => ({
        id: c.id,
        designation: designation.value,
        roles: checks.filter((c) => c.box.checked).map((c) => c.id),
        max_voltage_mv: optional(voltage),
        max_current_ma: optional(current),
        nominal_area_mm2: optional(area),
      }));
    });
    this.groups.refresh(cores);
  }
  setDisabled(disabled: boolean, composing = false) {
    this.root.disabled = disabled;
    this.add.disabled =
      disabled ||
      composing ||
      this.readers.length >= 256 ||
      !this.row?.new_cores.some((id) => !this.usedCores.has(id));
    this.groups.updateAvailability(disabled || composing);
  }
  value(): CableSource {
    if (!this.data) throw new Error('Choose a cable part');
    return {
      ...this.data,
      manufacturer: this.maker.value,
      order_code: this.code.value,
      description: this.description.value,
      source: this.source.value,
      cores: this.readers.map((r) => r()),
      construction: this.groups.value(),
    };
  }
}
