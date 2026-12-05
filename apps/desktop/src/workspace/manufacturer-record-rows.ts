/** Bounded information rows retain raw form values until catalogue publication. */
import { element, commandButton } from '../shared/controls/ui';
import { field } from '../shared/controls/form-fields';
type Column<T> = { key: keyof T; label: string; choices?: [string, string][]; multiline?: boolean };
export class ManufacturerRows<T extends object> {
  readonly root = element('fieldset', 'settings-form');
  private body = element('div', 'settings-form');
  private readers: (() => T)[] = [];
  constructor(
    private name: string,
    private columns: Column<T>[],
    private blank: () => T,
    private changed: () => void,
  ) {
    const add = commandButton(`Add ${name.toLocaleLowerCase()}`, 'add');
    add.onclick = () => {
      const rows = this.value();
      if (rows.length >= 32) return;
      rows.push(this.blank());
      this.bind(rows);
      this.changed();
    };
    this.root.append(element('legend', '', name), this.body, add);
  }
  bind(rows: T[]) {
    this.body.replaceChildren();
    this.readers = [];
    rows.forEach((value, i) => {
      const row = element('fieldset', 'settings-form');
      row.append(element('legend', '', `${this.name} ${i + 1}`));
      const fields = this.columns.map((c) => {
        const input = c.choices
          ? element('select', 'property-input')
          : c.multiline
            ? element('textarea', 'property-input')
            : element('input', 'property-input');
        if (c.choices)
          for (const [key, label] of c.choices)
            (input as HTMLSelectElement).append(new Option(label, key));
        input.value = String(value[c.key] ?? '');
        field(row, `${this.name} ${i + 1} ${c.label}`, input);
        input.addEventListener(c.choices ? 'change' : 'input', this.changed);
        return { c, input };
      });
      this.readers.push(() => {
        const result = { ...value };
        for (const { c, input } of fields) result[c.key] = input.value as T[keyof T];
        return result;
      });
      const remove = commandButton(
        `Remove ${this.name.toLocaleLowerCase()} ${i + 1}`,
        'delete',
        'Remove',
      );
      remove.onclick = () => {
        this.bind(this.value().filter((_, n) => n !== i));
        this.changed();
      };
      row.append(remove);
      this.body.append(row);
    });
  }
  value(): T[] {
    return this.readers.map((read) => read());
  }
}
