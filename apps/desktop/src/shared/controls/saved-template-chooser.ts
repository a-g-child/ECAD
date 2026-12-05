import { distinctChoiceLabels } from './choice-labels';
/** Saved-body selection shared by sheet creation, reassignment and creation defaults. */
import type { SavedTemplateRow } from '../../bridge/types';
import { renderTemplatePaper } from '../../template-preview';
import { element } from './ui';
import { unitPresentation, formatLength, unitLabel } from './dimensions';
export function templateCaption(row: SavedTemplateRow) {
  return `${row.preview?.name ?? row.label} · ${row.source} · ${formatLength(row.width)} × ${formatLength(row.height)} ${unitLabel()}${row.publication_number ? ` · Revision ${row.publication_number}` : ''}`;
}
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
    const choices = rows.filter((r) => r.new_assignments || r.key === current);
    const families = new Map(choices.map((row) => [row.definition, row.family]));
    const labels = distinctChoiceLabels([...families.values()]);
    const groups = new Map(
      [...families.keys()].map((key, index) => {
        const group = document.createElement('optgroup');
        group.label = labels[index];
        this.select.append(group);
        return [key, group] as const;
      }),
    );
    const names = distinctChoiceLabels(choices.map(templateCaption));
    for (const [index, row] of choices.entries()) {
      const name = names[index];
      const option = element('option', '', name);
      option.value = row.key;
      option.disabled = !row.new_assignments;
      groups.get(row.definition)!.append(option);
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
    unitPresentation(this.summary, (node) => {
      node.textContent = `Saved · ${row.source} · ${formatLength(row.width)} × ${formatLength(row.height)} ${unitLabel()} · ${orientation}${row.new_assignments ? '' : ' · retained legacy layout'}`;
    });
    this.identity.textContent = `Definition ${row.definition} · Revision ${row.revision} · Variant ${row.variant}. All sheet roles. Preview shows field placeholders.`;
    if (row.preview) {
      renderTemplatePaper(this.preview, row.preview);
      this.preview.setAttribute('viewBox', `-5 -5 ${width + 10} ${height + 10}`);
    }
  }
}
