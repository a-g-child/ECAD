/** Review complete bindings by stable pin and terminal IDs before any equipment is committed. */
import type { PinBinding, Snapshot, SymbolBody } from '../../bridge/types';
import { element } from '../../shared/controls/ui';
export class SymbolBindings {
  readonly root = element('fieldset', 'symbol-bindings');
  private fields: { pin: string; field: HTMLInputElement | HTMLSelectElement }[] = [];
  private existing = false;
  private collapsed = false;
  constructor(private changed: () => void) {
    this.root.append(element('legend', '', 'Pin-to-terminal mapping'));
  }
  render(
    body: SymbolBody | undefined,
    snapshot: Snapshot,
    existing: boolean,
    device: string,
    connector?: string,
  ) {
    this.existing = existing;
    this.fields = [];
    this.root.replaceChildren(element('legend', '', 'Pin-to-terminal mapping'));
    this.collapsed = !!body?.connector_contacts;
    if (!body) return;
    if (this.collapsed) {
      this.root.append(
        element(
          'p',
          'inspector-note',
          existing
            ? 'Uses the existing connector contacts. No terminals or wires are duplicated.'
            : `${body.connector_contacts} real contacts, presented as one cable attachment. Individual wiring can be drawn using a detailed symbol on another sheet.`,
        ),
      );
      return;
    }
    const group = snapshot.connectors.find((c) => c.device === device && c.id === connector);
    const terminals = snapshot.objects
      .filter(
        (r) =>
          r.target.kind === 'terminal' &&
          r.parent?.kind === 'device' &&
          r.parent.id === device &&
          (!group || group.contacts.some(([id]) => id === r.target.id)),
      )
      .sort((a, b) => a.label.localeCompare(b.label, undefined, { numeric: true }));
    const pins = [...body.pins].sort((a, b) =>
      a.label.localeCompare(b.label, undefined, { numeric: true }),
    );
    pins.forEach((pin, index) => {
      const field = existing
        ? element('select', 'property-input')
        : element('input', 'property-input');
      field.setAttribute('aria-label', `Terminal for pin ${pin.label}`);
      if (field instanceof HTMLSelectElement) {
        for (const terminal of terminals) {
          const option = element('option', '', terminal.label);
          option.value = terminal.target.id;
          field.append(option);
        }
        field.value =
          (
            terminals.find((t) =>
              group
                ? group.contacts.some(([id, n]) => id === t.target.id && n === pin.label)
                : t.label === `Terminal ${pin.label}`,
            ) ?? terminals[index]
          )?.target.id ?? '';
      } else field.value = pin.label;
      field.addEventListener('input', () => this.changed());
      field.addEventListener('change', () => this.changed());
      const row = element('label', 'settings-field');
      row.append(element('span', '', `Pin ${pin.label}`), field);
      this.root.append(row);
      this.fields.push({ pin: pin.id, field });
    });
    this.root.append(
      element(
        'p',
        'inspector-note',
        existing
          ? 'Every local pin must map to a different existing terminal. No electrical objects will be created.'
          : 'Each local pin creates one real terminal with the number shown here.',
      ),
    );
  }
  /** Saved default mappings own new terminal references; edit them in the separate mapper. */
  useDefault(numbers: Map<string, string>) {
    for (const { pin, field } of this.fields)
      if (field instanceof HTMLInputElement) {
        field.value = numbers.get(pin) ?? '';
        field.readOnly = true;
      }
  }
  get valid() {
    if (this.collapsed) return true;
    const values = this.fields.map((r) => r.field.value);
    return (
      values.length > 0 &&
      values.every((v) => v.trim() !== '') &&
      new Set(values).size === values.length
    );
  }
  get value(): PinBinding[] {
    return this.fields.map(({ pin, field }) => ({
      pin,
      terminal: this.existing ? field.value : null,
      number: this.existing ? null : field.value,
    }));
  }
}
