/** Deterministic discovery of registry actions; locations come from actual command surfaces. */
import type { ActionRow } from '../bridge/types';
import { ribbonDefinitions, type RibbonCommand } from './ribbon-definitions';
import { workspaceMenus } from './menu-definitions';

const normalize = (value: string) =>
  value.normalize('NFKC').toLowerCase().trim().replace(/\s+/gu, ' ');
const compare = (a: string, b: string) => (a < b ? -1 : a > b ? 1 : 0);
function contains(items: RibbonCommand[], id: string): boolean {
  return items.some((item) => item.action === id || (item.menu && contains(item.menu, id)));
}
export function commandLocation(action: ActionRow, editor = 'drawing'): string {
  if (action.id === 'workspace.palette') return 'Application header → Search commands';
  const preferred = editor === 'symbol' ? 'symbol' : editor === 'template' ? 'template' : '';
  const order = [preferred, 'electrical', 'review', 'drawing', 'library', 'template', 'symbol'];
  for (const id of new Set(order)) {
    const ribbon = ribbonDefinitions.find((ribbon) => ribbon.id === id);
    if (!ribbon) continue;
    const group = ribbon.groups.find((group) => contains(group.commands, action.id));
    if (group) return `${ribbon.label} → ${group.title}`;
    if (contains(ribbon.management ?? [], action.id)) return `${ribbon.label} → More`;
  }
  for (const [label, entries] of workspaceMenus)
    if (entries.some(([, id]) => id === action.id)) return `${label} menu`;
  return action.category ? `Command search · ${action.category}` : 'Command search';
}
export function searchCommands(actions: ActionRow[], query: string, editor = 'drawing') {
  const text = normalize(query),
    tokens = text.split(' ').filter(Boolean);
  return actions
    .flatMap((action) => {
      const location = commandLocation(action, editor);
      const label = normalize(action.label),
        id = normalize(action.id);
      const terms = (action.search_terms ?? []).map(normalize);
      const haystack = normalize(
        [label, id, action.description ?? '', action.category ?? '', location, ...terms].join(' '),
      );
      if (!tokens.every((token) => haystack.includes(token))) return [];
      const score = !text
        ? 5
        : label === text || id === text
          ? 0
          : label.startsWith(text)
            ? 1
            : tokens.every((token) => label.includes(token))
              ? 2
              : terms.includes(text)
                ? 3
                : 4;
      return [{ action, location, score, label }];
    })
    .sort(
      (a, b) => a.score - b.score || compare(a.label, b.label) || compare(a.action.id, b.action.id),
    );
}
