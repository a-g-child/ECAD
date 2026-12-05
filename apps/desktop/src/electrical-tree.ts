/** Electrical objects and drawing representations retain real property/selection identities. */
import type { Snapshot, Target } from './bridge/types';
import { keyOf } from './bridge/types';
import { element } from './shared/controls/ui';
import { treeIcon } from './shared/controls/tree-icon';
export function renderElectricalTree(
  container: HTMLElement,
  snapshot: Snapshot,
  selection: Target[],
  choose: (target: Target, add: boolean) => void,
  opened: Map<string, boolean>,
  menu: (event: MouseEvent, target: Target) => void,
  manageNets: () => void,
) {
  const selected = new Set(selection.map(keyOf));
  container.replaceChildren();
  const children = new Map<string, typeof snapshot.objects>();
  for (const row of snapshot.objects) {
    const key = row.parent ? keyOf(row.parent) : 'root';
    if (!children.has(key)) children.set(key, []);
    children.get(key)!.push(row);
  }
  const render = (row: Snapshot['objects'][number], depth: number): HTMLElement => {
    const key = keyOf(row.target);
    const descendants = children.get(key) ?? [];
    const button = element('button', 'tree-item');
    button.type = 'button';
    button.dataset.object = key;
    button.title = `${row.label}\n${row.target.kind} · ${row.target.id}`;
    button.classList.toggle('selected', selected.has(key));
    button.setAttribute('aria-pressed', String(selected.has(key)));
    button.append(treeIcon(row.target.kind), element('span', 'tree-label', row.label));
    button.addEventListener('click', (event) =>
      choose(row.target, event.shiftKey || event.metaKey || event.ctrlKey),
    );
    button.addEventListener('contextmenu', (event) => {
      event.preventDefault();
      event.stopPropagation();
      menu(event, row.target);
    });
    button.addEventListener('keydown', (event) => {
      if (event.isComposing || event.repeat || event.altKey || event.ctrlKey || event.metaKey)
        return;
      if (event.key !== 'ContextMenu' && !(event.shiftKey && event.key === 'F10')) return;
      event.preventDefault();
      event.stopPropagation();
      const box = button.getBoundingClientRect();
      menu(
        new MouseEvent('contextmenu', { clientX: box.left + 16, clientY: box.bottom }),
        row.target,
      );
    });
    if (!descendants.length) {
      button.style.paddingInlineStart = `calc(22px + ${depth} * var(--tree-indent))`;
      return button;
    }
    const details = element('details', 'tree-branch');
    details.dataset.object = key;
    details.dataset.node = key;
    details.open = opened.get(key) ?? depth < 2;
    const summary = element('summary');
    summary.style.paddingInlineStart = `calc(4px + ${depth} * var(--tree-indent))`;
    summary.append(button);
    details.append(summary);
    for (const child of descendants) details.append(render(child, depth + 1));
    return details;
  };
  const nets = element('details', 'tree-branch');
  nets.dataset.node = 'global-labels';
  nets.open = opened.get('global-labels') ?? true;
  const summary = element('summary', '', 'Global labels');
  const manage = element('button', 'tree-item', 'Manage named nets…');
  manage.dataset.action = 'project.nets.edit';
  manage.onclick = manageNets;
  nets.append(summary, manage);
  for (const [id, name] of snapshot.named_nets) {
    const item = element('div', 'tree-item');
    item.dataset.net = id;
    item.append(treeIcon('label'), element('span', 'tree-label', name));
    nets.append(item);
  }
  container.append(nets);
  const roots = children.get('root') ?? [];
  for (const [label, filter] of [
    ['FUNCTIONAL STRUCTURE', (r: (typeof roots)[number]) => r.target.kind !== 'view'],
    ['DRAWING VIEWS', (r: (typeof roots)[number]) => r.target.kind === 'view'],
  ] as const) {
    container.append(element('div', 'tree-section', label));
    for (const row of roots.filter(filter)) container.append(render(row, 0));
  }
}
