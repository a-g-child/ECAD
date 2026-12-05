/** Exact optional default-symbol reference; choosing it never changes a sheet representation. */
import { element } from '../shared/controls/ui';
import { field } from '../shared/controls/form-fields';
import { send, errorText } from '../bridge/transport';
import type { ManufacturerDefaultSymbol } from '../bridge/manufacturer-library-types';
export class ManufacturerDefaultSymbolField {
  readonly root = element('div', 'settings-form');
  private select = element('select', 'property-input');
  private current: ManufacturerDefaultSymbol | null = null;
  private choices: ManufacturerDefaultSymbol[] = [];
  constructor(
    changed: () => void,
    private report: (message: string) => void,
  ) {
    field(this.root, 'Symbol reference', this.select);
    this.select.onchange = () => {
      this.current =
        this.choices.find((s) => `${s.definition}:${s.revision}` === this.select.value) ??
        this.current;
      if (!this.select.value) this.current = null;
      changed();
    };
    this.root.append(
      element(
        'p',
        'settings-note',
        'An exact reference used to preselect the mapper. Use Assign to symbol to save pin links and placement defaults. Existing sheet assignments stay pinned.',
      ),
    );
    this.paint();
  }
  bind(value: ManufacturerDefaultSymbol | null) {
    this.current = value ? { ...value } : null;
    this.paint();
  }
  private paint() {
    const choices = [...this.choices];
    if (
      this.current &&
      !choices.some(
        (s) => s.definition === this.current!.definition && s.revision === this.current!.revision,
      )
    )
      choices.push({ ...this.current, label: `${this.current.label} · Reference unavailable` });
    this.select.replaceChildren(new Option('No default symbol', ''));
    for (const s of choices)
      this.select.append(new Option(s.label, `${s.definition}:${s.revision}`));
    this.select.value = this.current ? `${this.current.definition}:${this.current.revision}` : '';
  }
  async load() {
    try {
      const data = (await send({ type: 'symbol_library', request: { operation: 'query' } }))
        .symbol_library;
      if (!data) return;
      this.choices = data.revisions
        .filter((r) => !r.removed)
        .map((r) => {
          const [definition, revision] = r.body.key.split(':');
          return {
            definition,
            revision,
            label: `${r.body.name} · ${r.number ? `Revision ${r.number}` : 'Saved revision'} · ${r.source === 'project' ? 'Project' : 'Library'}`,
          };
        });
      this.paint();
    } catch (e) {
      this.report(
        `Symbol choices could not be loaded: ${errorText(e)}. Existing default references are retained.`,
      );
    }
  }
  value() {
    return this.current ? { ...this.current } : null;
  }
}
