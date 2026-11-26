/** Shared definition rows keep full literal names available alongside compact labels. */
import { element } from './ui';
import { treeIcon } from './tree-icon';

export function treeItem(label: string, kind: string, depth = 0): HTMLButtonElement {
  const button = element('button', 'tree-item definition-tree-item');
  button.type = 'button';
  button.title = label;
  button.style.paddingInlineStart = `calc(8px + ${depth} * var(--tree-indent))`;
  button.append(treeIcon(kind), element('span', 'tree-label', label));
  return button;
}

export function selectTreeItem(button: HTMLButtonElement, selected: boolean) {
  button.classList.toggle('selected', selected);
  button.setAttribute('aria-pressed', String(selected));
}
