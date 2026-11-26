/** Immutable manufacturer declarations, authored manually or viewed from the offline catalogue. */
import { element } from '../../shared/controls/ui';
import {
  field,
  options,
  text,
  exact,
  optional,
  kinds,
  roles,
  PartInterfaceFields,
} from './manufacturer-part-fields';
import type {
  ManufacturerPart,
  PartContact,
  PartReview,
} from '../../bridge/manufacturer-part-types';
export class ManufacturerSource {
  readonly root = element('fieldset', 'settings-form');
  private metadata = element('div', 'settings-form');
  private contacts = element('div', 'settings-form');
  private maker: HTMLInputElement;
  private code: HTMLInputElement;
  private description: HTMLInputElement;
  private source: HTMLInputElement;
  private kind = element('select', 'property-input');
  private connector: PartInterfaceFields;
  private add = element('button', 'plain', 'Add part contact');
  private row: PartReview | null = null;
  private data: ManufacturerPart | null = null;
  private readers: (() => PartContact)[] = [];
  constructor(
    private changed: () => void,
    private contactsChanged: () => void,
  ) {
    this.root.append(element('legend', '', 'Part declaration'));
    this.maker = text(this.metadata, 'Manufacturer', '', changed);
    this.code = text(this.metadata, 'Order code', '', changed);
    this.description = text(this.metadata, 'Part description', '', changed);
    this.source = text(this.metadata, 'Declaration source', '', changed);
    options(this.kind, kinds, 'device');
    field(this.metadata, 'Part classification', this.kind);
    this.kind.onchange = changed;
    this.connector = new PartInterfaceFields('Part', changed);
    this.add.onclick = () => {
      if (!this.row || !this.data) return;
      const contacts = this.value().terminals;
      const id = this.row.new_contacts.find((id) => !contacts.some((c) => c.id === id));
      if (!id) return;
      contacts.push({ id, designation: '', roles: [], max_voltage_mv: null, max_current_ma: null });
      this.renderContacts(contacts);
      this.contactsChanged();
      this.changed();
    };
    this.root.append(this.metadata, this.connector.root, this.contacts, this.add);
  }
  bind(row: PartReview, part: ManufacturerPart, editable: boolean) {
    this.row = row;
    this.data = structuredClone(part);
    this.root.disabled = !editable;
    this.add.hidden = !editable;
    this.maker.value = part.manufacturer;
    this.code.value = part.order_code;
    this.description.value = part.description;
    this.source.value = part.source;
    this.kind.value = part.kind;
    this.connector.bind(part.interface);
    this.renderContacts(part.terminals);
  }
  private renderContacts(contacts: PartContact[]) {
    this.contacts.replaceChildren();
    this.readers = [];
    contacts.forEach((c, i) => {
      const row = element('fieldset', 'settings-form');
      row.append(element('legend', '', `Part contact ${i + 1}`));
      const designation = text(row, `Part contact ${i + 1} identifier`, c.designation, () => {
        this.changed();
        this.contactsChanged();
      });
      const checks = roles.map((r) => {
        const box = element('input');
        box.type = 'checkbox';
        box.checked = c.roles.includes(r.id);
        box.onchange = this.changed;
        field(row, `Part contact ${i + 1} supports ${r.label}`, box);
        return { box, id: r.id };
      });
      const voltage = exact(
          row,
          `Part contact ${i + 1} maximum voltage (mV)`,
          c.max_voltage_mv,
          this.changed,
        ),
        current = exact(
          row,
          `Part contact ${i + 1} maximum current (mA)`,
          c.max_current_ma,
          this.changed,
        );
      const remove = element('button', 'plain', `Remove part contact ${i + 1}`);
      remove.onclick = () => {
        this.renderContacts(this.value().terminals.filter((t) => t.id !== c.id));
        this.contactsChanged();
        this.changed();
      };
      row.append(remove);
      this.contacts.append(row);
      this.readers.push(() => ({
        id: c.id,
        designation: designation.value,
        roles: checks.filter((r) => r.box.checked).map((r) => r.id),
        max_voltage_mv: optional(voltage),
        max_current_ma: optional(current),
      }));
    });
    this.add.disabled = contacts.length >= 256;
  }
  setDisabled(disabled: boolean) {
    this.root.disabled = disabled;
    this.add.disabled = this.readers.length >= (this.row?.new_contacts.length ?? 0);
  }
  value(): ManufacturerPart {
    if (!this.data) throw new Error('Choose a part');
    return {
      ...this.data,
      manufacturer: this.maker.value,
      order_code: this.code.value,
      description: this.description.value,
      source: this.source.value,
      kind: this.kind.value,
      interface: this.connector.value(),
      terminals: this.readers.map((r) => r()),
    };
  }
}
