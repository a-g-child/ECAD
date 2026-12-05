/** Catalogue facets form a tree of descendant scopes; navigation never changes a published part. */
import { element, icon } from '../shared/controls/ui';
import type { ManufacturerPart } from '../bridge/manufacturer-part-types';
import type { ManufacturerLibraryData } from '../bridge/manufacturer-library-types';
export interface ManufacturerScope {
  source: 'all' | 'device' | 'connector' | 'project' | 'removed';
  manufacturer?: string;
  series?: string;
  model?: string;
  definition?: string;
}
const definition = (p: ManufacturerPart) => p.key.split(':')[0];
export function manufacturerInScope(
  p: ManufacturerPart,
  data: ManufacturerLibraryData,
  scope: ManufacturerScope,
) {
  const removed = data.removed.includes(definition(p));
  return (
    (scope.source === 'removed' ? removed : scope.source === 'project' || !removed) &&
    (!['device', 'connector'].includes(scope.source) || p.kind === scope.source) &&
    (scope.manufacturer === undefined || p.manufacturer === scope.manufacturer) &&
    (scope.series === undefined || (data.details[p.key]?.series ?? '') === scope.series) &&
    (scope.model === undefined || (data.details[p.key]?.record?.model ?? '') === scope.model) &&
    (!scope.definition || definition(p) === scope.definition)
  );
}
export class ManufacturerLibraryTree {
  readonly root = element('nav', 'symbol-library-tree');
  private expanded = new Set<string>();
  private locked = false;
  constructor(private choose: (scope: ManufacturerScope) => void) {
    this.root.setAttribute('role', 'tree');
    this.root.setAttribute('aria-label', 'Manufacturer part categories');
    this.root.onkeydown = (e) => {
      if (e.isComposing || this.locked || e.ctrlKey || e.metaKey || e.altKey) return;
      const nodes = [...this.root.querySelectorAll<HTMLElement>('[role="treeitem"]')].filter(
        (n) => n.getClientRects().length,
      );
      const at = (e.target as Element).closest<HTMLElement>('[role="treeitem"]');
      if (!at) return;
      const i = nodes.indexOf(at);
      let next: HTMLElement | undefined;
      if (e.key === 'ArrowDown') next = nodes[Math.min(i + 1, nodes.length - 1)];
      if (e.key === 'ArrowUp') next = nodes[Math.max(i - 1, 0)];
      if (e.key === 'Home') next = nodes[0];
      if (e.key === 'End') next = nodes.at(-1);
      const branch = at.parentElement instanceof HTMLDetailsElement ? at.parentElement : null;
      if (e.key === 'ArrowRight' && branch) {
        if (!branch.open) branch.open = true;
        else next = nodes[i + 1];
      }
      if (e.key === 'ArrowLeft') {
        if (branch?.open) branch.open = false;
        else
          next =
            (branch ? branch.parentElement : at.parentElement)
              ?.closest('details')
              ?.querySelector('summary') ?? undefined;
      }
      if (next) {
        nodes.forEach((n) => (n.tabIndex = n === next ? 0 : -1));
        next.focus();
      }
      if (['ArrowDown', 'ArrowUp', 'ArrowLeft', 'ArrowRight', 'Home', 'End'].includes(e.key))
        e.preventDefault();
    };
  }
  controls(locked: boolean) {
    this.locked = locked;
    this.root.inert = locked;
    this.root.setAttribute('aria-disabled', String(locked));
    for (const b of this.root.querySelectorAll('button')) b.disabled = locked;
  }
  render(
    data: ManufacturerLibraryData,
    scope: ManufacturerScope,
    search: (p: ManufacturerPart) => boolean,
    searching: boolean,
  ) {
    const focused = this.root.contains(document.activeElement)
      ? (document.activeElement as HTMLElement).dataset.scope
      : undefined;
    const current = JSON.stringify(scope);
    this.root.replaceChildren();
    const count = (rows: ManufacturerPart[]) => new Set(rows.map(definition)).size;
    const item = (
      label: string,
      value: ManufacturerScope,
      rows: ManufacturerPart[],
      parent: HTMLElement,
      branch: boolean,
    ) => {
      const key = JSON.stringify(value);
      const node = branch
        ? element('summary', 'library-tree-item')
        : element('button', 'library-tree-item');
      node.setAttribute('role', 'treeitem');
      node.setAttribute('aria-label', label);
      node.setAttribute('aria-selected', String(key === current));
      node.tabIndex = -1;
      node.dataset.scope = key;
      node.title = label;
      node.append(
        icon(branch ? 'folder' : 'parts'),
        element('span', 'tree-label', `${label} (${count(rows)})`),
      );
      let target = parent;
      if (branch) {
        const details = element('details', 'library-tree-branch');
        details.open = searching || this.expanded.has(key);
        const group = element('div', 'library-tree-group');
        group.setAttribute('role', 'group');
        details.append(node, group);
        parent.append(details);
        details.ontoggle = () => {
          node.setAttribute('aria-expanded', String(details.open));
          if (!searching && details.isConnected) {
            if (details.open) this.expanded.add(key);
            else this.expanded.delete(key);
          }
        };
        node.setAttribute('aria-expanded', String(details.open));
        target = group;
        node.onclick = (e) => {
          e.preventDefault();
          if (this.locked) return;
          if (details.open) this.expanded.delete(key);
          else this.expanded.add(key);
          this.choose(value);
        };
      } else {
        (node as HTMLButtonElement).type = 'button';
        node.onclick = () => {
          if (!this.locked) this.choose(value);
        };
        parent.append(node);
      }
      return target;
    };
    const axes = ['manufacturer', 'series', 'model'] as const;
    const descend = (
      parent: HTMLElement,
      rows: ManufacturerPart[],
      value: ManufacturerScope,
      depth: number,
    ) => {
      if (depth === axes.length) {
        const latest = new Map<string, ManufacturerPart>();
        for (const p of rows) latest.set(definition(p), p);
        for (const p of [...latest.values()].sort((a, b) =>
          a.order_code.localeCompare(b.order_code),
        ))
          item(
            p.order_code,
            { ...value, definition: definition(p) },
            rows.filter((r) => definition(r) === definition(p)),
            parent,
            false,
          );
        return;
      }
      const axis = axes[depth];
      const groups = new Map<string, ManufacturerPart[]>();
      for (const p of rows) {
        const name =
          axis === 'manufacturer'
            ? p.manufacturer
            : axis === 'series'
              ? (data.details[p.key]?.series ?? '')
              : (data.details[p.key]?.record?.model ?? '');
        const group = groups.get(name) ?? [];
        group.push(p);
        groups.set(name, group);
      }
      for (const [name, group] of [...groups].sort((a, b) => a[0].localeCompare(b[0]))) {
        const child = { ...value, [axis]: name };
        const host = item(
          name || (axis === 'series' ? 'No series' : 'No model'),
          child,
          group,
          parent,
          true,
        );
        descend(host, group, child, depth + 1);
      }
    };
    item(
      'All parts',
      { source: 'all' },
      data.parts.filter((p) => manufacturerInScope(p, data, { source: 'all' }) && search(p)),
      this.root,
      false,
    );
    for (const [source, label] of [
      ['device', 'Devices'],
      ['connector', 'Connectors'],
      ['project', 'Project declarations'],
      ['removed', 'Removed parts'],
    ] as const) {
      const value = { source };
      const rows = (source === 'project' ? data.project_parts : data.parts).filter(
        (p) => manufacturerInScope(p, data, value) && search(p),
      );
      const host = item(label, value, rows, this.root, true);
      descend(host, rows, value, 0);
    }
    const nodes = [...this.root.querySelectorAll<HTMLElement>('[role="treeitem"]')];
    const restore = nodes.find((n) => n.dataset.scope === focused);
    (restore ?? nodes[0]).tabIndex = 0;
    restore?.focus({ preventScroll: true });
    this.controls(this.locked);
  }
}
