/** Sheet-owned overrides retain unmatched values and keep template defaults distinct. */
import type { SheetField, SheetEntry } from '../../bridge/types';
import { element } from './ui';
import { textEditor } from '../../text';
export class SheetEntries {
  readonly root = element('div', 'settings-form saved-template-details');
  private values: SheetEntry[] = [];
  update(
    definition: string | null,
    fields: SheetField[],
    entries: SheetEntry[],
    changed: () => void,
  ) {
    this.values = structuredClone(entries);
    this.root.replaceChildren(element('h3', '', 'Sheet entries'));
    for (const field of fields) {
      if (!field.id || !definition) continue;
      const index = () =>
        this.values.findIndex((v) => v.definition === definition && v.field === field.id);
      const explicit = element('input');
      explicit.type = 'checkbox';
      explicit.checked = index() >= 0;
      explicit.setAttribute('aria-label', `Override ${field.label}`);
      const input = textEditor('property-input property-text', 2);
      input.setAttribute('aria-label', `Sheet entry ${field.label}`);
      input.value = this.values[index()]?.value ?? field.default ?? '';
      const note = element('p', 'settings-note');
      const sync = () => {
        const missing = field.required && !input.value.trim();
        note.textContent = `${field.kind} · ${explicit.checked ? 'Sheet value' : field.default === null ? 'Enter a sheet value' : 'Template default'}${missing ? ' · Required value is missing' : ''}`;
      };
      const save = () => {
        const i = index();
        if (i >= 0) this.values.splice(i, 1);
        if (explicit.checked)
          this.values.push({ definition, field: field.id!, value: input.value });
        else input.value = field.default ?? '';
        sync();
        changed();
      };
      explicit.addEventListener('change', save);
      input.addEventListener('input', () => {
        explicit.checked = true;
        save();
      });
      const label = element('label', 'settings-field');
      label.append(explicit, element('span', '', field.label));
      this.root.append(label, input, note);
      sync();
    }
    const retained = entries.filter(
      (e) => e.definition !== definition || !fields.some((f) => f.id === e.field),
    );
    if (retained.length) {
      const detail = element('details');
      detail.append(element('summary', '', `${retained.length} retained unmatched values`));
      for (const entry of retained)
        detail.append(
          element('p', 'settings-note', `${entry.definition} / ${entry.field}: ${entry.value}`),
        );
      this.root.append(detail);
    }
    this.root.hidden = fields.length === 0 && retained.length === 0;
  }
  entries() {
    return structuredClone(this.values);
  }
}
