import type { BindCatalogueMenu } from '../../shared/controls/catalogue-item-menu';
/** Searchable category → definition tree; exact revisions are selected in the inspector, shared with list selection. */
import type { SymbolLibraryData, LibraryRevision } from '../../bridge/types';
import { element } from '../../shared/controls/ui';
import { treeIcon } from '../../shared/controls/tree-icon';
export interface LibraryScope {
  source: string;
  category?: string;
  definition?: string;
}
export const rowKey = (row: LibraryRevision) => `${row.source}:${row.body.key}`;
export function categoryPath(data: SymbolLibraryData, id: string | null): string {
  const names: string[] = [];
  const seen = new Set<string>();
  while (id && !seen.has(id)) {
    seen.add(id);
    const c = data.categories.find((c) => c.id === id);
    if (!c) break;
    names.unshift(c.name);
    id = c.parent;
  }
  return names.join(' / ');
}
export function matches(data: SymbolLibraryData, row: LibraryRevision, search: string) {
  const text = [
    row.body.name,
    row.description,
    ...row.tags,
    categoryPath(data, row.category),
    ...row.body.pins.map((p) => p.label),
    ...(data.assignments ?? []).filter((a) => a.symbol === row.body.key).map((a) => a.label),
    row.number ? `revision ${row.number}` : '',
  ]
    .join(' ')
    .toLowerCase();
  return search
    .toLowerCase()
    .trim()
    .split(/\s+/)
    .filter(Boolean)
    .every((term) => text.includes(term));
}
function categoryWithin(data: SymbolLibraryData, id: string | null, ancestor: string) {
  while (id && id !== ancestor) id = data.categories.find((c) => c.id === id)?.parent ?? null;
  return !!id;
}
export function inScope(data: SymbolLibraryData, row: LibraryRevision, scope: LibraryScope) {
  if (scope.source === 'removed') {
    if (row.source !== 'library' || !row.removed) return false;
  } else if (row.removed || (scope.source !== 'all' && row.source !== scope.source)) return false;
  if (scope.definition && row.definition !== scope.definition) return false;
  if (scope.category) {
    let c = row.category;
    while (c && c !== scope.category) c = data.categories.find((v) => v.id === c)?.parent ?? null;
    if (!c) return false;
  }
  return true;
}
export class LibraryTree {
  readonly root = element('div', 'symbol-library-tree');
  private expanded = new Set(['source:library', 'source:builtin', 'source:project']);
  constructor(
    private scope: (scope: LibraryScope) => void,
    private select: (row: LibraryRevision) => void,
    private bindMenu: BindCatalogueMenu<LibraryRevision>,
    private assign?: (symbol: string, part: string) => void,
  ) {
    this.root.setAttribute('role', 'tree');
    this.root.setAttribute('aria-label', 'Symbol categories and revisions');
    this.root.addEventListener('keydown', (event) => {
      const nodes = [...this.root.querySelectorAll<HTMLElement>('[role="treeitem"]')].filter(
        (n) => n.getClientRects().length,
      );
      const at = (event.target as Element).closest<HTMLElement>('[role="treeitem"]');
      if (!at) return;
      const i = nodes.indexOf(at);
      let next: HTMLElement | undefined;
      if (event.key === 'ArrowDown') next = nodes[Math.min(nodes.length - 1, i + 1)];
      if (event.key === 'ArrowUp') next = nodes[Math.max(0, i - 1)];
      if (event.key === 'Home') next = nodes[0];
      if (event.key === 'End') next = nodes.at(-1);
      if (event.key === 'ArrowRight' && at.parentElement instanceof HTMLDetailsElement) {
        if (!at.parentElement.open) at.parentElement.open = true;
        else next = nodes[i + 1];
      }
      if (event.key === 'ArrowLeft') {
        const details = at.parentElement instanceof HTMLDetailsElement ? at.parentElement : null;
        if (details?.open) details.open = false;
        else
          next = at.parentElement?.parentElement?.closest('details')?.querySelector('summary') as
            HTMLElement | undefined;
      }
      if (next) {
        event.preventDefault();
        nodes.forEach((n) => (n.tabIndex = n === next ? 0 : -1));
        next.focus();
      } else if (['ArrowLeft', 'ArrowRight'].includes(event.key)) event.preventDefault();
    });
  }
  render(data: SymbolLibraryData, search: string, selected: string) {
    const focused = (document.activeElement as HTMLElement | null)?.dataset.treeKey;
    const restore = !!focused && this.root.contains(document.activeElement);
    this.root.replaceChildren();
    const leaf = (label: string, kind: string, click: () => void) => {
      const b = element('button', 'library-tree-item');
      b.title = label;
      b.append(treeIcon(kind), element('span', 'tree-label', label));
      b.type = 'button';
      b.setAttribute('role', 'treeitem');
      b.tabIndex = -1;
      b.addEventListener('click', click);
      return b;
    };
    const branch = (
      parent: HTMLElement,
      key: string,
      label: string,
      click: () => void,
      kind = 'folder',
    ) => {
      const details = element('details', 'library-tree-branch');
      details.open = !!search || this.expanded.has(key);
      const summary = element('summary', 'library-tree-item');
      summary.title = label;
      summary.setAttribute('aria-label', label);
      summary.append(treeIcon(kind), element('span', 'tree-label', label));
      summary.setAttribute('role', 'treeitem');
      summary.tabIndex = -1;
      summary.setAttribute('aria-expanded', String(details.open));
      summary.dataset.treeKey = key;
      if (key === 'source:library') summary.dataset.libraryCategory = '';
      if (key.startsWith('category:'))
        summary.dataset.libraryCategory = key.slice('category:'.length);
      summary.addEventListener('click', (event) => {
        event.preventDefault();
        if (!search) {
          if (details.open) this.expanded.delete(key);
          else this.expanded.add(key);
        }
        click();
      });
      const group = element('div', 'library-tree-group');
      group.setAttribute('role', 'group');
      details.append(summary, group);
      details.addEventListener('toggle', () => {
        summary.setAttribute('aria-expanded', String(details.open));
        if (!search && details.isConnected) {
          if (details.open) this.expanded.add(key);
          else this.expanded.delete(key);
        }
      });
      parent.append(details);
      return group;
    };
    const all = leaf('All symbols', 'symbol', () => this.scope({ source: 'all' }));
    all.dataset.treeKey = 'all';
    all.dataset.libraryCategory = '';
    this.root.append(all);
    for (const [source, label] of [
      ['builtin', 'Built-in'],
      ['library', 'My library'],
      ['project', 'In this project'],
      ['removed', 'Removed'],
    ]) {
      if (source === 'removed' && !data.revisions.some((r) => r.removed)) continue;
      const rows = data.revisions.filter(
        (r) => inScope(data, r, { source }) && matches(data, r, search),
      );
      const group = branch(
        this.root,
        `source:${source}`,
        `${label} (${new Set(rows.map((r) => r.definition)).size})`,
        () => this.scope({ source }),
        source === 'removed' ? 'removed' : 'folder',
      );
      const definitions = (parent: HTMLElement, list: LibraryRevision[]) => {
        for (const id of [...new Set(list.map((r) => r.definition))].sort()) {
          const versions = list
            .filter((r) => r.definition === id)
            .sort(
              (a, b) =>
                Number(b.number ?? 0) - Number(a.number ?? 0) ||
                a.body.key.localeCompare(b.body.key),
            );
          const preferred =
            versions.find((r) => rowKey(r) === selected) ??
            versions.find((r) => r.recommended) ??
            versions[0];
          const assignments = (data.assignments ?? []).filter(
            (a) => a.symbol === preferred.body.key,
          );
          const choose = () => {
            this.scope({ source, definition: id });
            this.select(preferred);
          };
          if (assignments.length) {
            const children = branch(
              parent,
              `${source}:${id}`,
              preferred.body.name,
              choose,
              'symbol',
            );
            this.bindMenu(children.previousElementSibling as HTMLElement, preferred);
            for (const assignment of assignments) {
              const item = leaf(
                `${assignment.label}${assignment.default ? ' · Default' : ''}`,
                'device',
                () => this.assign?.(assignment.symbol, assignment.part),
              );
              item.dataset.treeKey = `${source}:${id}:${assignment.part}`;
              children.append(item);
            }
          } else {
            const item = leaf(preferred.body.name, 'symbol', choose);
            item.dataset.treeKey = `${source}:${id}`;
            this.bindMenu(item, preferred);
            item.setAttribute(
              'aria-selected',
              String(versions.some((r) => rowKey(r) === selected)),
            );
            parent.append(item);
          }
        }
      };
      if (source === 'library') {
        const categories = (parent: HTMLElement, id: string | null) => {
          for (const c of data.categories
            .filter((c) => c.parent === id)
            .sort((a, b) => a.name.localeCompare(b.name))) {
            const list = rows.filter((r) => inScope(data, r, { source, category: c.id }));
            const terms = search.toLowerCase().trim().split(/\s+/).filter(Boolean);
            const categoryMatch = data.categories.some(
              (child) =>
                categoryWithin(data, child.id, c.id) &&
                terms.every((term) => categoryPath(data, child.id).toLowerCase().includes(term)),
            );
            if (search && !list.length && !categoryMatch) continue;
            const node = branch(parent, `category:${c.id}`, c.name, () =>
              this.scope({ source, category: c.id }),
            );
            categories(node, c.id);
            definitions(
              node,
              rows.filter((r) => r.category === c.id),
            );
          }
        };
        categories(group, null);
        definitions(
          group,
          rows.filter((r) => !r.category),
        );
      } else definitions(group, rows);
    }
    this.root.querySelector<HTMLElement>('[role="treeitem"]')?.setAttribute('tabindex', '0');
    if (restore)
      [...this.root.querySelectorAll<HTMLElement>('[data-tree-key]')]
        .find((n) => n.dataset.treeKey === focused)
        ?.focus();
  }
}
