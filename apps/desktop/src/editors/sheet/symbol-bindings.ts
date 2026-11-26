/** Review complete bindings by stable pin and terminal IDs before any equipment is committed. */
import type { PinBinding, Snapshot, SymbolBody } from '../../bridge/types';
import { element } from '../../shared/controls/ui';
export class SymbolBindings {
  readonly root = element('fieldset', 'symbol-bindings');
  private fields: { pin: string; field: HTMLInputElement | HTMLSelectElement }[] = [];
  private existing = false;
  constructor(private changed: () => void) {
    this.root.append(element('legend', '', 'Pin-to-terminal mapping'));
  }
  render(body: SymbolBody | undefined, snapshot: Snapshot, existing: boolean, device: string) {
    this.existing = existing;
    this.fields = [];
    this.root.replaceChildren(element('legend', '', 'Pin-to-terminal mapping'));
    if (!body) return;
    const terminals = snapshot.objects
      .filter(
        (r) =>
          r.target.kind === 'terminal' && r.parent?.kind === 'device' && r.parent.id === device,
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
          (terminals.find((t) => t.label === `Terminal ${pin.label}`) ?? terminals[index])?.target
            .id ?? '';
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
  get valid() {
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
