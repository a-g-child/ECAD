import type { BindCatalogueMenu } from '../../shared/controls/catalogue-item-menu';
/** A configurable results grid. Selection always targets a concrete cable save. */
import { element } from '../../shared/controls/ui';
import type { CableCategory, LibraryCable } from '../../bridge/cable-library-types';
import { CatalogueGrid } from '../../shared/controls/catalogue-grid';
import { categoryPath } from './cable-browser-tree';

const defaults = ['Cable type', 'Cores', 'Category', 'Revision'];
const attributes: Record<string, string> = {
  class: 'Cable class',
  area_mm2: 'Area per core (mm²)',
  material: 'Conductor material',
  insulation: 'Insulation material',
  fire_rating: 'Fire classification',
  outer_diameter_mm: 'Outer diameter (mm)',
  installation_bend_radius_mm: 'Minimum installation bend radius (mm)',
  flex_bend_radius_mm: 'Minimum continuous-flex bend radius (mm)',
  impedance_ohm: 'Characteristic impedance (Ω)',
  attenuation_db_per_100m: 'Attenuation (dB/100 m)',
  attenuation_frequency_mhz: 'Measurement frequency (MHz)',
  end_a: 'Factory end A',
  end_b: 'Factory end B',
};
const extras = [
  'Description',
  'Tags',
  'Manufacturer',
  'Part reference',
  'Datasheet or source',
  ...Object.values(attributes),
];
function customFields(row: LibraryCable) {
  return [
    ...row.properties.map((p) => ['Property · ' + p.label, p.value]),
    ...row.groups.flatMap((g) =>
      g.properties.map((p) => ['Property · ' + g.name + ' / ' + p.label, p.value]),
    ),
  ];
}
export class CableResults {
  readonly root = element('section', 'cable-library-results');
  private heading = element('h3');
  private body = element('tbody');
  private empty = element('p', 'settings-note', 'No matching cable types.');
  private rows: LibraryCable[] = [];
  private values = new Map<string, Map<string, string>>();
  private grid: CatalogueGrid;
  private selection?: string;
  constructor(
    search: HTMLInputElement,
    private select: (row: LibraryCable) => boolean,
    private bindMenu: BindCatalogueMenu<LibraryCable>,
  ) {
    const table = element('table', 'cable-library-table');
    table.setAttribute('aria-label', 'Cable types');
    this.grid = new CatalogueGrid(
      table,
      'ecad.cable-columns.v1',
      defaults,
      extras,
      [38, 20, 23, 19],
      [22, 14, 18, 16],
      () => this.render(),
    );
    table.append(this.body);
    const toolbar = element('div', 'cable-results-heading');
    toolbar.append(this.heading, search, this.grid.tools);
    this.root.append(toolbar, this.grid.filterBar, table, this.empty);
  }
  update(rows: LibraryCable[], categories: CableCategory[], catalogue: LibraryCable[]) {
    this.rows = rows;
    const paths = new Map(categories.map((c) => [c.id, categoryPath(categories, c.id)]));
    const custom = new Set<string>();
    for (const row of catalogue) for (const [key] of customFields(row)) custom.add(key);
    this.grid.setChoices([...defaults, ...extras, ...[...custom].sort()]);
    this.values.clear();
    for (const r of rows) {
      const cells = new Map<string, string>([
        ['Cable type', r.name],
        ['Cores', r.cores],
        ['Revision', r.number],
        ['Category', paths.get(r.category ?? '') ?? 'Uncategorised'],
        ['Description', r.description],
        ['Tags', r.tags.join(', ')],
        ['Manufacturer', r.manufacturer],
        ['Part reference', r.part_number],
        ['Datasheet or source', r.reference],
      ]);
      for (const [id, label] of Object.entries(attributes))
        cells.set(label, r.attributes[id] ?? '');
      for (const [label, value] of customFields(r)) cells.set(label, value);
      this.values.set(r.key, cells);
    }
    this.render();
  }
  controls(composing: boolean) {
    this.grid.controls(composing);
  }
  highlight(definition?: string) {
    this.selection = definition;
    for (const row of this.body.rows)
      this.grid.markResult(
        row,
        row.dataset.cableDefinition!,
        row.dataset.cableDefinition === definition,
      );
  }
  private render() {
    const value = (row: LibraryCable, key: string) => this.values.get(row.key)?.get(key) ?? '';
    const sorted = this.rows
      .filter((r) => this.grid.matches((k) => value(r, k)))
      .sort((a, b) => {
        const order = value(a, this.grid.sort).localeCompare(value(b, this.grid.sort), undefined, {
          numeric: true,
        });
        return (
          (this.grid.descending ? -order : order) ||
          a.name.localeCompare(b.name) ||
          a.definition.localeCompare(b.definition)
        );
      });
    this.grid.markSort();
    const focused = this.body.contains(document.activeElement)
      ? (document.activeElement as HTMLElement).dataset.resultKey
      : undefined;
    this.body.replaceChildren(
      ...sorted.map((row) => {
        const tr = element('tr');
        tr.dataset.cableDefinition = row.definition;
        tr.dataset.cableKey = row.key;
        this.bindMenu(tr, row);
        this.grid.bindResult(tr, row.definition, () => this.select(row));
        for (const key of this.grid.visible) {
          const cell = tr.insertCell();
          if (key === 'Cable type') {
            const name = element('button', 'plain', row.name);
            name.dataset.resultKey = row.key;
            name.title = [row.description, row.tags.join(', ')].filter(Boolean).join('\n');
            cell.append(name);
          } else cell.textContent = value(row, key);
        }
        return tr;
      }),
    );
    if (focused)
      this.body
        .querySelector<HTMLElement>(`[data-result-key="${CSS.escape(focused)}"]`)
        ?.focus({ preventScroll: true });
    this.heading.textContent = `${sorted.length} cable type${sorted.length === 1 ? '' : 's'}`;
    this.empty.hidden = !!sorted.length;
    this.highlight(this.selection);
  }
}
