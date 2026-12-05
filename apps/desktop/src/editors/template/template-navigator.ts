/** Project the library catalogue and variant navigator; selection remains in TemplateEditor. */
import type {
  TemplateCell,
  TemplateTable,
  TemplateVariant,
  TemplateView,
} from '../../bridge/types';
import { native } from '../../bridge/transport';
import { commandButton, element } from '../../shared/controls/ui';
import { treeItem, selectTreeItem } from '../../shared/controls/tree-item';
import type { TemplateSelection } from './template-selection';
import { dimensionSummary } from '../../shared/controls/dimensions';
import { TemplateCatalogue } from './template-catalogue';
export class TemplateNavigator {
  readonly root = element('div', 'editor-content');
  private save = commandButton('Save template to library', 'save', 'Save template');
  private catalog: TemplateCatalogue;
  private structure = element('nav', 'template-structure');
  private publication = element('details', 'property-section saved-template-details');
  constructor(
    private owner: {
      operation: (id: string, key?: string) => void;
      browse: () => void;
      save: () => void;
      paper: () => void;
      table: (table: TemplateTable) => void;
      cell: (table: TemplateTable, cell: TemplateCell) => void;
      artwork: (id: string) => void;
      menu: (event: MouseEvent) => void;
    },
  ) {
    this.catalog = new TemplateCatalogue(owner.operation);
    const toolbar = element('div', 'template-catalogue-actions');
    if (native) {
      const browse = commandButton('Browse template library', 'open', 'Template library');
      browse.onclick = owner.browse;
      toolbar.append(browse);
    } else {
      this.root.append(this.catalog.root);
    }
    this.save.onclick = owner.save;
    toolbar.append(this.save);
    this.root.append(toolbar, this.publication, this.structure);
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
  lockCatalog(locked: boolean, canSave: boolean) {
    this.catalog.lock(locked);
    this.save.disabled = locked || !canSave;
  }
  confirmLibraryDeletion() {
    this.catalog.confirmDelete(this.root);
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
    this.catalog.update(view);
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
        this.owner.menu(e);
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
          this.owner.menu(e);
        });
        this.structure.append(b);
      }
    }
    for (const [i, graphic] of variant.graphics.entries()) {
      const item = treeItem(`Artwork ${i + 1} · ${graphic.kind}`, graphic.kind);
      item.dataset.templateArtwork = graphic.id;
      item.addEventListener('click', () => this.owner.artwork(graphic.id));
      item.addEventListener('contextmenu', (event) => {
        this.owner.artwork(graphic.id);
        this.owner.menu(event);
      });
      this.structure.append(item);
    }
  }
}
