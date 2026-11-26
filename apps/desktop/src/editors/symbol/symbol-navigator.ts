/** Project identified artwork and local pins; selection remains owned by SymbolEditor. */
import type { SymbolEditorRow } from '../../bridge/types';
import { cornerBounds } from '../../shared/drawing/rectangle';
import { element } from '../../shared/controls/ui';
import { treeItem, selectTreeItem } from '../../shared/controls/tree-item';
import { selectionKey, type SymbolSelection } from './symbol-geometry';

export function renderSymbolNavigator(
  container: HTMLElement,
  view: SymbolEditorRow,
  selection: SymbolSelection[],
  select: (value: SymbolSelection | null, add: boolean) => void,
) {
  const focused = container.contains(document.activeElement)
    ? (document.activeElement as HTMLElement)
    : null;
  const focusKey =
    focused?.dataset.symbolObject ?? (focused?.dataset.symbolBody === '' ? 'body' : null);
  const help = element('details', 'inspector-note');
  help.open = container.querySelector('details')?.open ?? false;
  help.append(
    element('summary', '', 'Editing help'),
    element(
      'p',
      '',
      'Drag from empty space left to right to enclose pins and artwork, or right to left to select what the box touches. Hold Shift to add to the selection. Drag a selected group to move it, or drag a vertex to reshape a path. Escape cancels the current operation.',
    ),
    element(
      'p',
      '',
      'Save to the project or library. Existing placements keep their saved revision.',
    ),
  );
  container.replaceChildren();
  const add = (label: string, kind: string, value: SymbolSelection | null) => {
    const button = treeItem(label, kind, value ? 1 : 0);
    if (value) button.dataset.symbolObject = selectionKey(value);
    else button.dataset.symbolBody = '';
    selectTreeItem(
      button,
      value ? selection.some((s) => selectionKey(s) === selectionKey(value)) : !selection.length,
    );
    button.addEventListener('click', (event) => select(value, event.shiftKey));
    container.append(button);
  };
  add('Symbol body', 'symbol', null);
  let path = 0;
  for (const a of view.artwork) {
    if (a.shape.kind === 'path') {
      const index = path++;
      add(`Path ${index + 1}`, 'path', { kind: 'path', index, id: a.id });
    } else if (a.shape.kind === 'text') {
      add(`Text: ${a.shape.content}`, 'text', { kind: 'artwork', id: a.id });
    } else {
      const { w, e, n, s } = cornerBounds(a.shape.a, a.shape.b);
      const circle = e - w === s - n;
      add(circle ? 'Circle' : 'Ellipse', circle ? 'circle' : 'ellipse', {
        kind: 'artwork',
        id: a.id,
      });
    }
  }
  view.pins.forEach((pin, i) =>
    add(`Pin ${pin.label.trim() ? pin.label : `(${i + 1}, unlabelled)`}`, 'pin', {
      kind: 'pin',
      id: pin.id,
    }),
  );
  container.append(help);
  if (focusKey)
    [...container.querySelectorAll<HTMLButtonElement>('button.tree-item')]
      .find((b) => (b.dataset.symbolObject ?? 'body') === focusKey)
      ?.focus({ preventScroll: true });
}
