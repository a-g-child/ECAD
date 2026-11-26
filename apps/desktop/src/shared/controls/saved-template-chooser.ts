/** Saved-body selection shared by sheet creation, reassignment and creation defaults. */
import type { SavedTemplateRow } from '../../bridge/types';
import { renderTemplatePaper } from '../../template-preview';
import { element } from './ui';
export class SavedTemplateChooser {
  readonly element = element('div', 'saved-template-choice');
  private details = element('details', 'saved-template-details');
  private summary = element('summary', 'saved-template-summary');
  private identity = element('p', 'settings-note');
  private preview = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
  private rows: SavedTemplateRow[] = [];
  private inherited: string | null = null;
  constructor(readonly select: HTMLSelectElement) {
    this.preview.setAttribute('role', 'img');
    this.preview.setAttribute('aria-label', 'Saved template preview · field placeholders');
    this.details.append(this.summary, this.identity, this.preview);
    this.element.append(select, this.details);
    select.addEventListener('change', () => this.render());
  }
  update(rows: SavedTemplateRow[], current: string, inherited?: string) {
    this.rows = rows;
    this.inherited = inherited ?? null;
    this.select.replaceChildren();
    if (inherited !== undefined) {
      const option = element('option', '', 'Default document template');
      option.value = '';
      this.select.append(option);
    }
    const counts = new Map<string, number>();
    for (const row of rows) counts.set(row.label, (counts.get(row.label) ?? 0) + 1);
    for (const row of rows.filter((r) => r.new_assignments || r.key === current)) {
      const name =
        (counts.get(row.label) ?? 0) > 1
          ? `${row.label} · definition ${row.definition} · revision ${row.revision} · variant ${row.variant}`
          : row.label;
      const option = element('option', '', name);
      option.value = row.key;
      option.disabled = !row.new_assignments;
      this.select.append(option);
    }
    this.select.value = current;
    this.render();
  }
  inherit(key: string) {
    this.inherited = key;
    this.render();
  }
  private render() {
    const row = this.rows.find((r) => r.key === (this.select.value || this.inherited));
    this.details.hidden = !row;
    this.preview.replaceChildren();
    if (!row) return;
    const width = Number(row.width) / 1000,
      height = Number(row.height) / 1000;
    const orientation = width === height ? 'Square' : width > height ? 'Landscape' : 'Portrait';
    this.summary.textContent = `Saved · ${row.source} · ${width} × ${height} mm · ${orientation}${row.new_assignments ? '' : ' · retained legacy layout'}`;
    this.identity.textContent = `Definition ${row.definition} · Revision ${row.revision} · Variant ${row.variant}. All sheet roles. Preview shows field placeholders.`;
    if (row.preview) {
      renderTemplatePaper(this.preview, row.preview);
      this.preview.setAttribute('viewBox', `-5 -5 ${width + 10} ${height + 10}`);
    }
  }
}
