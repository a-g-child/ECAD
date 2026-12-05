import type { BindCatalogueMenu } from '../../shared/controls/catalogue-item-menu';
/** Explorer categories remain logical identities, independent of files and cable revisions. */
import { element, icon } from '../../shared/controls/ui';
import type {
  CableCategory,
  CableLibraryData,
  LibraryCable,
} from '../../bridge/cable-library-types';
export function categoryPath(categories: CableCategory[], id: string | null): string {
  const names: string[] = [];
  const seen = new Set<string>();
  while (id && !seen.has(id)) {
    seen.add(id);
    const c = categories.find((c) => c.id === id);
    if (!c) break;
    names.unshift(c.name);
    id = c.parent;
  }
  return names.join(' / ');
}
export function inCategory(categories: CableCategory[], id: string | null, parent: string) {
  const seen = new Set<string>();
  while (id && !seen.has(id)) {
    if (id === parent) return true;
    seen.add(id);
    id = categories.find((c) => c.id === id)?.parent ?? null;
  }
  return false;
}
export function matchesCable(row: LibraryCable, categories: CableCategory[], query: string) {
  const text = [
    row.name,
    row.description,
    row.manufacturer,
    row.part_number,
    row.reference,
    row.cores,
    ...row.tags,
    categoryPath(categories, row.category),
    ...Object.values(row.attributes ?? {}),
    ...(row.groups ?? []).flatMap((g) => [
      g.name,
      ...g.properties.flatMap((p) => [p.label, p.value]),
    ]),
    ...row.properties.flatMap((p) => [p.label, p.value]),
  ]
    .join(' ')
    .toLocaleLowerCase();
  return query
    .trim()
    .toLocaleLowerCase()
    .split(/\s+/)
    .every((term) => text.includes(term));
}
/** One browser row per definition, retaining visibility when a catalogue has no recommendation. */
export function currentCableTypes(revisions: LibraryCable[]) {
  const rows = new Map<string, LibraryCable>();
  for (const row of revisions) {
    const old = rows.get(row.definition);
    if (
      !old ||
      row.recommended ||
      (!old.recommended && Number(row.sequence ?? row.number) > Number(old.sequence ?? old.number))
    )
      rows.set(row.definition, row);
  }
  return [...rows.values()];
}
export class CableBrowserTree {
  readonly root = element('nav', 'cable-library-tree');
  private expanded = new Set<string>();
  constructor(
    private choose: (scope: string) => void,
    private select: (row: LibraryCable) => void,
    private bindMenu: BindCatalogueMenu<LibraryCable>,
  ) {
    this.root.setAttribute('aria-label', 'Cable library categories');
    this.root.addEventListener('keydown', (event) => {
      if (
        event.isComposing ||
        event.ctrlKey ||
        event.metaKey ||
        !['ArrowDown', 'ArrowUp', 'Home', 'End'].includes(event.key)
      )
        return;
      const nodes = [...this.root.querySelectorAll<HTMLElement>('button,summary')].filter(
        (n) => n.getClientRects().length,
      );
      const index = nodes.indexOf(document.activeElement as HTMLElement);
      const next =
        event.key === 'Home'
          ? 0
          : event.key === 'End'
            ? nodes.length - 1
            : (index + (event.key === 'ArrowDown' ? 1 : -1) + nodes.length) % nodes.length;
      event.preventDefault();
      nodes[next]?.focus();
    });
  }
  render(data: CableLibraryData, scope: string, rows: LibraryCable[], query: string) {
    const focused = this.root.contains(document.activeElement)
      ? (document.activeElement as HTMLElement).dataset.scope
      : undefined;
    this.root.replaceChildren();
    const button = (label: string, selected: boolean, click: () => void) => {
      const b = element('button', 'library-tree-item', label);
      b.setAttribute('aria-pressed', String(selected));
      b.addEventListener('click', click);
      return b;
    };
    for (const [id, label] of [
      ['all', 'All cables'],
      ['uncategorised', 'Uncategorised'],
      ['removed', 'Removed'],
    ]) {
      const entry = button(label, scope === id, () => this.choose(id));
      if (id === 'all') entry.dataset.libraryCategory = '';
      this.root.append(entry);
    }
    const branch = (parent: string | null, host: HTMLElement) => {
      for (const c of data.categories
        .filter((c) => c.parent === parent)
        .sort((a, b) => a.name.localeCompare(b.name))) {
        const matches = rows.filter(
          (r) => !r.removed && inCategory(data.categories, r.category, c.id),
        );
        const details = element('details', 'library-tree-branch'),
          summary = element('summary', 'library-tree-item');
        details.open = !!query || this.expanded.has(c.id);
        details.addEventListener('toggle', () => {
          if (!query) {
            if (details.open) this.expanded.add(c.id);
            else this.expanded.delete(c.id);
          }
        });
        summary.dataset.scope = c.id;
        summary.dataset.libraryCategory = c.id;
        summary.setAttribute('aria-selected', String(scope === c.id));
        summary.append(icon('folder'), element('span', '', `${c.name} (${matches.length})`));
        summary.addEventListener('click', (event) => {
          event.preventDefault();
          if (details.open) this.expanded.delete(c.id);
          else this.expanded.add(c.id);
          details.open = !details.open;
          this.choose(c.id);
        });
        details.append(summary);
        const children = element('div', 'library-tree-group');
        branch(c.id, children);
        for (const r of matches.filter((r) => r.category === c.id)) {
          const b = button(`${r.name} · ${r.cores} cores`, false, () => this.select(r));
          b.dataset.scope = r.key;
          this.bindMenu(b, r);
          b.prepend(icon('cable'));
          children.append(b);
        }
        details.append(children);
        host.append(details);
      }
    };
    branch(null, this.root);
    if (focused)
      [...this.root.querySelectorAll<HTMLElement>('[data-scope]')]
        .find((n) => n.dataset.scope === focused)
        ?.focus({ preventScroll: true });
  }
}
