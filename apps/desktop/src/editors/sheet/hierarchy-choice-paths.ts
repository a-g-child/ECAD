import type { HierarchyReview } from '../../bridge/hierarchy-types';

/** Qualify ambiguous names using the containing subsystem chain. Keep exact target IDs intact. */
export function hierarchyChoicePaths(row: HierarchyReview): HierarchyReview {
  const scopes = new Map(row.subsystems.map((s) => [s.id, s]));
  function path(scope: string | null) {
    const labels: string[] = [];
    while (scope) {
      const parent = scopes.get(scope);
      if (!parent) break;
      labels.unshift(parent.label);
      scope = parent.scope;
    }
    return labels.join(' / ') || 'Project root';
  }
  function qualify<T extends { label: string }>(items: T[], scope: (item: T) => string | null) {
    const names = new Set<string>();
    const repeated = new Set<string>();
    for (const item of items) {
      if (names.has(item.label)) repeated.add(item.label);
      names.add(item.label);
    }
    return items.map((item) =>
      repeated.has(item.label) ? { ...item, label: path(scope(item)) + ' / ' + item.label } : item,
    );
  }
  return {
    ...row,
    subsystems: qualify(row.subsystems, (s) => s.scope),
    devices: qualify(row.devices, (d) => d.scope),
    terminals: qualify(row.terminals, (t) => t.scope),
    ports: qualify(row.ports, (p) => p.subsystem),
  };
}
