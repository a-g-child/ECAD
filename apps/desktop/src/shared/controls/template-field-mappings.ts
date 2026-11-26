/** Explicit copies retain source values; automatic matching uses semantic identity only. */
import type { SavedTemplateRow, SheetEntry } from '../../bridge/types';
import { element } from './ui';
import { textEditor } from '../../text';
export class TemplateFieldMappings {
  readonly root = element('div', 'settings-form');
  private fields: { field: string; choice: HTMLSelectElement; value: HTMLTextAreaElement }[] = [];
  constructor(
    target: SavedTemplateRow | undefined,
    source: SavedTemplateRow,
    entries: SheetEntry[],
    changed: () => void,
  ) {
    for (const field of target?.preview?.fields ?? []) {
      if (!field.id) continue;
      const group = element('fieldset');
      group.append(
        element(
          'legend',
          '',
          `${field.label} · ${field.kind}${field.required ? ' · Required' : ''}`,
        ),
      );
      const choice = element('select', 'property-input');
      choice.setAttribute('aria-label', `Value mapping ${field.label}`);
      const add = (key: string, label: string) => {
        const o = element('option', '', label);
        o.value = key;
        choice.append(o);
      };
      add('auto', 'Keep matching identity or use template default');
      add('value', 'Enter explicit value');
      add('default', 'Use target default and clear the override');
      const sources = new Map<string, string>();
      for (const f of source.preview?.fields ?? [])
        if (
          f.id &&
          (f.default !== null ||
            entries.some((e) => e.definition === source.definition && e.field === f.id))
        )
          sources.set(f.id, f.label);
      for (const entry of entries.filter((e) => e.definition === source.definition))
        if (!sources.has(entry.field)) sources.set(entry.field, `Retained field ${entry.field}`);
      for (const [id, label] of sources) add(`source:${id}`, `Copy ${label}`);
      const value = textEditor('property-input property-text', 2);
      value.setAttribute('aria-label', `Mapped value ${field.label}`);
      value.value =
        entries.find((e) => e.definition === source.definition && e.field === field.id)?.value ??
        field.default ??
        '';
      value.readOnly = true;
      choice.addEventListener('change', () => {
        value.readOnly = choice.value !== 'value';
        if (choice.value === 'default') value.value = field.default ?? '';
        else if (choice.value === 'auto')
          value.value =
            entries.find((e) => e.definition === source.definition && e.field === field.id)
              ?.value ??
            field.default ??
            '';
        else if (choice.value.startsWith('source:')) {
          const id = choice.value.slice(7);
          value.value =
            entries.find((e) => e.definition === source.definition && e.field === id)?.value ??
            source.preview?.fields.find((f) => f.id === id)?.default ??
            '';
        }

        changed();
      });
      value.addEventListener('input', changed);
      group.append(choice, value);
      this.root.append(group);
      this.fields.push({ field: field.id, choice, value });
    }
    this.root.hidden = this.fields.length === 0;
  }
  mappings() {
    return this.fields
      .filter((f) => f.choice.value !== 'auto')
      .map((f) => ({
        field: f.field,
        source: f.choice.value.startsWith('source:') ? f.choice.value.slice(7) : null,
        value: f.choice.value === 'value' ? f.value.value : null,
      }));
  }
}
