import type { BindCatalogueMenu } from '../../shared/controls/catalogue-item-menu';
/** One sorted exact-revision result projection shared by list and lazy thumbnail presentations. */
import type { LibraryRevision, SymbolLibraryData } from '../../bridge/types';
import { commandButton, element } from '../../shared/controls/ui';
import { CatalogueGrid } from '../../shared/controls/catalogue-grid';
import { categoryPath, rowKey } from './library-tree';
import { SymbolThumbnails } from './symbol-thumbnails';
type Mode = 'list' | 'thumbnails';
const columns = ['Name', 'Category', 'Pins', 'Revision', 'Source'];
const numericOrder = new Intl.Collator(undefined, { numeric: true });

export function resultRows(rows: LibraryRevision[], selected: LibraryRevision | null) {
  const groups = new Map<string, LibraryRevision[]>();
  for (const r of rows) {
    const key = `${r.source}:${r.definition}`;
    const group = groups.get(key) ?? [];
    group.push(r);
    groups.set(key, group);
  }
  return [...groups.values()].map((versions) => {
    versions.sort(
      (a, b) =>
        Number(b.number ?? 0) - Number(a.number ?? 0) || a.body.key.localeCompare(b.body.key),
    );
    return (
      versions.find((r) => selected && rowKey(r) === rowKey(selected)) ??
      versions.find((r) => r.recommended) ??
      versions[0]
    );
  });
}
export class LibraryResults {
  readonly root = element('div', 'symbol-library-results');
  private table = element('table', 'symbol-library-list');
  private body = element('tbody');
  private grid = new CatalogueGrid(
    this.table,
    'ecad.symbol-columns.v1',
    columns,
    ['Description', 'Tags'],
    [30, 23, 11, 21, 15],
    [16, 14, 10, 16, 13],
    () => {
      this.scroll = { list: 0, thumbnails: 0 };
      this.sortRows();
      this.paint();
    },
  );
  private viewport = element('div', 'symbol-results-viewport');
  private thumbnails = new SymbolThumbnails(this.viewport);
  private modes = new Map<Mode, HTMLButtonElement>();
  private mode: Mode = 'list';
  private scroll: Record<Mode, number> = { list: 0, thumbnails: 0 };
  private data: SymbolLibraryData | null = null;
  private rows: LibraryRevision[] = [];
  private selected: LibraryRevision | null = null;
  private query = '';
  constructor(
    search: HTMLInputElement,
    private owner: {
      select: (row: LibraryRevision) => boolean;
      edit: (row: LibraryRevision) => void;
      bindMenu: BindCatalogueMenu<LibraryRevision>;
      count: (visible: number) => void;
    },
  ) {
    try {
      if (localStorage.getItem('ecad.symbol-library.view') === 'thumbnails')
        this.mode = 'thumbnails';
    } catch {
      /* Session preferences remain usable without storage. */
    }
    const bar = element('div', 'symbol-result-views');
    bar.setAttribute('role', 'group');
    bar.setAttribute('aria-label', 'Symbol result view');
    for (const [mode, label] of [
      ['list', 'List view'],
      ['thumbnails', 'Thumbnail view'],
    ] as const) {
      const button = commandButton(label, mode === 'list' ? 'table' : 'grid', '');
      button.addEventListener('click', () => {
        this.scroll[this.mode] = this.viewport.scrollTop;
        this.mode = mode;
        try {
          localStorage.setItem('ecad.symbol-library.view', mode);
        } catch {
          /* Keep the session choice. */
        }
        this.paint();
      });
      this.modes.set(mode, button);
      bar.append(button);
    }
    bar.append(search, this.grid.tools);
    this.table.append(this.body);
    this.root.append(bar, this.grid.filterBar, this.viewport);
  }
  render(
    data: SymbolLibraryData,
    rows: LibraryRevision[],
    selected: LibraryRevision | null,
    query: string,
  ) {
    this.scroll[this.mode] = query === this.query ? this.viewport.scrollTop : 0;
    if (query !== this.query) this.scroll = { list: 0, thumbnails: 0 };
    const previous = this.rows;
    const sameQuery = query === this.query && data === this.data;
    this.query = query;
    this.data = data;
    this.rows = resultRows(rows, selected);
    this.sortRows();
    this.selected = selected;
    // Preserve pointer targets and keyboard focus between a click and its double-click.
    if (
      sameQuery &&
      previous.length === this.rows.length &&
      previous.every((r, i) => r === this.rows[i])
    ) {
      const key = selected && `${selected.source}:${selected.definition}`;
      for (const button of this.viewport.querySelectorAll<HTMLElement>('[data-result-key]')) {
        const chosen = button.dataset.resultKey === key;
        const tr = button.closest('tr');
        if (tr) this.grid.markResult(tr, button.dataset.resultKey!, chosen);
        else {
          button.classList.toggle('selected', chosen);
          button.setAttribute('aria-pressed', String(chosen));
        }
      }
      return;
    }
    this.paint();
  }
  private value(row: LibraryRevision, key: string) {
    switch (key) {
      case 'Pins':
        return String(row.body.pins.length);
      case 'Revision':
        return row.number
          ? `Revision ${row.number}${row.recommended ? ' · Recommended' : ''}`
          : 'Saved revision';
      case 'Source':
        return row.source;
      case 'Category':
        return categoryPath(this.data!, row.category);
      case 'Name':
        return row.body.name;
      case 'Description':
        return row.description;
      case 'Tags':
        return row.tags.join(', ');
      default:
        return '';
    }
  }
  private sortRows() {
    const value = (r: LibraryRevision) => this.value(r, this.grid.sort);
    this.rows.sort((a, b) => {
      const order = numericOrder.compare(value(a), value(b));
      return (
        (this.grid.descending ? -order : order) ||
        a.body.name.localeCompare(b.body.name) ||
        a.source.localeCompare(b.source) ||
        a.definition.localeCompare(b.definition)
      );
    });
  }
  private paint() {
    const focused = (document.activeElement as HTMLElement | null)?.dataset.resultKey;
    const restore = !!focused && this.viewport.contains(document.activeElement);
    this.thumbnails.reset();
    this.viewport.querySelector(':scope > .settings-note')?.remove();
    for (const [mode, b] of this.modes) b.setAttribute('aria-pressed', String(mode === this.mode));
    this.grid.tools.hidden = this.mode !== 'list';
    this.body.replaceChildren();
    this.grid.markSort();
    const content = this.mode === 'list' ? this.table : element('div', 'symbol-thumbnail-grid');
    content.setAttribute('aria-label', 'Symbol library results');
    const visible = this.rows.filter((r) => this.grid.matches((k) => this.value(r, k)));
    this.owner.count(visible.length);
    for (const row of visible) {
      const key = `${row.source}:${row.definition}`;
      const button = element(
        'button',
        this.mode === 'list' ? 'plain' : 'symbol-thumbnail',
        this.mode === 'list' ? row.body.name : undefined,
      );
      button.type = 'button';
      button.dataset.resultKey = key;
      const chosen =
        this.selected?.definition === row.definition && this.selected?.source === row.source;
      button.setAttribute('aria-pressed', String(chosen));
      if (this.mode === 'thumbnails') button.onclick = () => this.owner.select(row);
      button.addEventListener('dblclick', () => this.owner.edit(row));
      button.addEventListener('keydown', (event) => {
        if (event.isComposing) return;
        if (event.key === 'Enter' && !event.repeat) {
          event.preventDefault();
          this.owner.edit(row);
        } else if (
          ['ArrowDown', 'ArrowUp', 'ArrowLeft', 'ArrowRight', 'Home', 'End'].includes(event.key)
        ) {
          event.preventDefault();
          const buttons = [
            ...this.viewport.querySelectorAll<HTMLButtonElement>('[data-result-key]'),
          ];
          const at = buttons.indexOf(button);
          const index =
            event.key === 'Home'
              ? 0
              : event.key === 'End'
                ? buttons.length - 1
                : at + (['ArrowDown', 'ArrowRight'].includes(event.key) ? 1 : -1);
          const next = buttons[index];
          if (next) {
            next.click();
            this.viewport
              .querySelector<HTMLElement>(`[data-result-key="${next.dataset.resultKey}"]`)
              ?.focus();
          }
        }
      });
      const revision = row.number
        ? `Revision ${row.number}${row.recommended ? ' · Recommended' : ''}`
        : 'Saved revision';
      if (this.mode === 'list') {
        const tr = element('tr');
        this.owner.bindMenu(tr, row);
        this.grid.bindResult(tr, key, () => this.owner.select(row));
        tr.addEventListener('dblclick', (event) => {
          if (!(event.target as Element).closest('[data-result-key]')) this.owner.edit(row);
        });
        for (const column of this.grid.visible) {
          const cell = tr.insertCell();
          if (column === 'Name') cell.append(button);
          else cell.textContent = this.value(row, column);
        }
        this.grid.markResult(tr, key, chosen);
        this.body.append(tr);
      } else {
        this.owner.bindMenu(button, row);
        button.classList.toggle('selected', chosen);
        button.setAttribute(
          'aria-label',
          `${row.body.name} · ${row.body.pins.length} pins · ${revision} · ${row.source}`,
        );
        const art = element('span', 'symbol-thumbnail-art');
        art.setAttribute('aria-hidden', 'true');
        button.append(
          art,
          element('strong', 'symbol-thumbnail-name', row.body.name),
          element('span', 'settings-note', `${row.body.pins.length} pins · ${revision}`),
          element(
            'span',
            'settings-note',
            `${categoryPath(this.data!, row.category) || 'Uncategorised'} · ${row.source}`,
          ),
        );
        content.append(button);
        this.thumbnails.observe(art, row.body);
      }
    }
    if (this.viewport.firstElementChild !== content) this.viewport.replaceChildren(content);
    if (!visible.length)
      this.viewport.append(
        element('p', 'settings-note', 'No symbols match this scope and search.'),
      );
    this.viewport.scrollTop = this.scroll[this.mode];
    if (restore)
      this.viewport
        .querySelector<HTMLElement>(`[data-result-key="${focused}"]`)
        ?.focus({ preventScroll: true });
  }
}
