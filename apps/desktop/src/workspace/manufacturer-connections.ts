/** Catalogue connection references are information; count changes never create real terminals. */
import { element } from '../shared/controls/ui';
import { field } from '../shared/controls/form-fields';
import type { ManufacturerConnection } from '../bridge/manufacturer-library-types';
export class ManufacturerConnections {
  readonly root = element('fieldset', 'settings-form');
  private count = element('input', 'property-input');
  private rows = element('div', 'settings-form');
  private pool: ManufacturerConnection[] = [];
  private readers: (() => ManufacturerConnection)[] = [];
  constructor(private changed: () => void) {
    this.root.append(element('legend', '', 'Connections'));
    this.count.inputMode = 'numeric';
    this.count.placeholder = 'Unknown';
    field(this.root, 'Number of connections', this.count);
    this.root.append(
      element(
        'p',
        'settings-note',
        'Optional for every part type. References and notes such as “24V” help identify connections; they do not declare ratings or create wiring.',
      ),
      this.rows,
    );
    this.count.oninput = () => {
      this.capture();
      this.render();
      changed();
    };
  }
  bind(value: ManufacturerConnection[] | null, fresh = false) {
    this.pool = structuredClone(value ?? []);
    if (fresh) for (const c of this.pool) c.id = crypto.randomUUID().replaceAll('-', '');
    this.count.value = value === null ? '' : String(value.length);
    this.readers = [];
    this.render();
  }
  private length(): number | null {
    if (this.count.value === '') return null;
    return /^\d+$/.test(this.count.value) && Number(this.count.value) <= 256
      ? Number(this.count.value)
      : NaN;
  }
  validationError(): string | null {
    if (Number.isNaN(this.length())) {
      for (let parent = this.count.parentElement; parent; parent = parent.parentElement)
        if (parent instanceof HTMLDetailsElement) parent.open = true;
      this.count.focus();
      return 'Enter a whole number of connections from 0 to 256, or leave it unknown.';
    }
    return null;
  }
  private capture() {
    this.readers.forEach((read, i) => {
      this.pool[i] = read();
    });
  }
  private render() {
    const count = this.length();
    this.rows.replaceChildren();
    this.readers = [];
    if (count === null || Number.isNaN(count)) return;
    for (let i = 0; i < count; i++) {
      const c = this.pool[i] ?? {
        id: crypto.randomUUID().replaceAll('-', ''),
        reference: String(i + 1),
        details: '',
      };
      this.pool[i] = c;
      const row = element('fieldset', 'settings-form');
      row.append(element('legend', '', `Connection ${i + 1}`));
      const reference = element('input', 'property-input'),
        details = element('input', 'property-input');
      reference.value = c.reference;
      details.value = c.details;
      field(row, `Connection ${i + 1} reference`, reference);
      field(row, `Connection ${i + 1} details`, details);
      reference.oninput = details.oninput = this.changed;
      this.readers.push(() => ({ ...c, reference: reference.value, details: details.value }));
      this.rows.append(row);
    }
  }
  value(): ManufacturerConnection[] | null {
    this.capture();
    const count = this.length();
    return count === null ? null : this.pool.slice(0, count);
  }
}
