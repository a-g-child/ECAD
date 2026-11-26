/** Project the library catalogue and variant navigator; selection remains in TemplateEditor. */
import type {
  TemplateCell,
  TemplateTable,
  TemplateVariant,
  TemplateView,
} from '../../bridge/types';
import { element } from '../../shared/controls/ui';
import { treeItem, selectTreeItem } from '../../shared/controls/tree-item';
import type { TemplateSelection } from './template-selection';
import { dimensionSummary } from '../../shared/controls/dimensions';
export class TemplateNavigator {
  readonly root = element('div', 'editor-content');
  private catalog = element('select', 'property-input');
  private structure = element('nav', 'template-structure');
  private publication = element('details', 'property-section saved-template-details');
  constructor(
    private owner: {
      open: (key: string) => void;
      paper: () => void;
      table: (table: TemplateTable) => void;
      cell: (table: TemplateTable, cell: TemplateCell) => void;
      artwork: (id: string) => void;
      properties: () => void;
    },
  ) {
    this.catalog.setAttribute('aria-label', 'Saved template variants');
    const open = element('button', 'plain', 'Open selected template');
    open.dataset.action = 'template.open';
    open.addEventListener('click', () => owner.open(this.catalog.value));
    this.root.append(this.catalog, open, this.publication, this.structure);
  }
  select(selected: TemplateSelection) {
    for (const b of this.structure.querySelectorAll<HTMLButtonElement>('button.tree-item')) {
      const active =
        selected.kind === 'paper'
          ? b.dataset.templatePaper !== undefined
          : selected.kind === 'artwork'
            ? b.dataset.templateArtwork === selected.id
            : selected.kind === 'cells' &&
              ((b.dataset.templateTable === selected.table && !!selected.whole) ||
                (b.dataset.cellTable === selected.table &&
                  selected.cells.includes(b.dataset.templateCell ?? '')));
      selectTreeItem(b, active);
    }
  }
  focusCatalog() {
    this.catalog.focus();
  }
  update(view: TemplateView, variant: TemplateVariant) {
    const identity = element('div', 'property-section-body');
    identity.append(
      element('p', 'settings-note', `Definition: ${view.definition}`),
      element(
        'p',
        'settings-note',
        view.published ? `Published: ${view.published}` : 'Not yet published',
      ),
    );
    this.publication.replaceChildren(
      element('summary', '', view.dirty ? 'Unsaved template changes' : 'Saved template revision'),
      identity,
    );
    const selected = this.catalog.value;
    const counts = new Map<string, number>();
    for (const [, label] of view.catalog) counts.set(label, (counts.get(label) ?? 0) + 1);
    this.catalog.replaceChildren(
      ...view.catalog.map(([key, label]) => {
        const repeated = counts.get(label)! > 1;
        const o = element(
          'option',
          '',
          repeated ? `${label} · ${key.slice('saved:'.length)}` : label,
        );
        o.value = key;
        return o;
      }),
    );
    if (view.catalog.some(([key]) => key === selected)) this.catalog.value = selected;
    this.structure.replaceChildren();
    const props = treeItem('Template properties', 'sheet');
    props.dataset.templatePaper = '';
    props.addEventListener('click', this.owner.paper);
    this.structure.append(props);
    for (const [index, table] of variant.tables.entries()) {
      const selectTable = treeItem(`Table ${index + 1} · select all cells`, 'table');
      selectTable.dataset.templateTable = table.id;
      const choose = () => this.owner.table(table);
      selectTable.addEventListener('click', choose);
      selectTable.addEventListener('contextmenu', (e) => {
        e.preventDefault();
        choose();
        this.owner.properties();
      });
      this.structure.append(selectTable);
      this.structure.append(dimensionSummary(table.bounds, 'Table · '));
      for (const cell of table.cells) {
        const b = treeItem(cell.caption || 'Blank cell', 'cell', 1);
        b.dataset.templateCell = cell.id;
        b.dataset.cellTable = table.id;
        b.addEventListener('click', () => this.owner.cell(table, cell));
        b.addEventListener('contextmenu', (e) => {
          e.preventDefault();
          this.owner.cell(table, cell);
          this.owner.properties();
        });
        this.structure.append(b);
      }
    }
    for (const [i, graphic] of variant.graphics.entries()) {
      const item = treeItem(`Artwork ${i + 1} · ${graphic.kind}`, graphic.kind);
      item.dataset.templateArtwork = graphic.id;
      item.addEventListener('click', () => this.owner.artwork(graphic.id));
      this.structure.append(item);
    }
  }
}
