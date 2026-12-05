/** Explorer mode/expansion/focus belong to the open workspace, outside document history. */
import type { Shell } from './workspace/shell';
import type { Context, Snapshot, Target, Revision } from './bridge/types';
import { keyOf } from './bridge/types';
import { element } from './shared/controls/ui';
import { renderElectricalTree } from './electrical-tree';
import { renderPageTree } from './page-tree';
import { SheetTreeDrag } from './sheet-tree-drag';
type Mode = 'pages' | 'electrical';
export class ProjectExplorer {
  rendered: () => void = () => {};
  private reorder: SheetTreeDrag;
  private mode: Mode = 'pages';
  private snapshot: Snapshot | null = null;
  private selection: Target[] = [];
  private sheet = '';
  private locked = false;
  private expansion = { pages: new Map<string, boolean>(), electrical: new Map<string, boolean>() };
  constructor(
    private shell: Shell,
    private choose: (t: Target, add: boolean) => void,
    private showSheet: (id: string) => void,
    private sheetMenu: (event: MouseEvent, id: string) => void,
    private action: (id: string) => void,
    private projectMenu: (event: MouseEvent, document?: string, folder?: string) => void,
    private electricalMenu: (event: MouseEvent, target: Target) => void,
    reorder: {
      enabled: () => boolean;
      context: () => Context;
      file: (id: string, folder: string, context: Context) => Promise<void>;
      move: (id: string, index: number, context: Context) => Promise<void>;
    },
  ) {
    this.reorder = new SheetTreeDrag(shell.tree, reorder);
    shell.tree.addEventListener('contextmenu', (event) => {
      // Sheet and branch rows handle their own menus and stop propagation.
      if (this.mode !== 'pages') return;
      event.preventDefault();
      if (this.snapshot && !this.locked) this.projectMenu(event);
    });
    for (const [mode, label, name] of [
      ['pages', 'Pages', 'Project pages'],
      ['electrical', 'Electrical', 'Electrical explorer'],
    ] as const) {
      const button = element('button', 'plain explorer-mode', label);
      button.type = 'button';
      button.dataset.mode = mode;
      button.dataset.action = `workspace.explorer.${mode}`;
      button.setAttribute('aria-label', name);
      button.addEventListener('click', () => action(button.dataset.action!));
      shell.explorerModes.append(button);
    }
    this.paintMode();
  }
  update(snapshot: Snapshot, selection: Target[], sheet: string, replaced = false) {
    if (replaced) {
      this.expansion = { pages: new Map(), electrical: new Map() };
      this.shell.tree.replaceChildren();
    }
    this.reorder.update(snapshot);
    this.snapshot = snapshot;
    this.selection = selection;
    this.sheet = sheet;
    this.render();
  }
  show(mode: Mode) {
    this.reorder.clear();
    this.captureExpansion();
    this.mode = mode;
    this.shell.tree.replaceChildren();
    this.paintMode();
    this.render();
    this.shell.explorerModes.querySelector<HTMLButtonElement>(`[data-mode="${mode}"]`)?.focus();
  }
  /** Reveal an exact existing target without changing document selection or camera. */
  reveal(target: Target, revision: Revision) {
    if (!this.snapshot || JSON.stringify(this.snapshot.revision) !== JSON.stringify(revision))
      return;
    const key = keyOf(target);
    if (!this.snapshot.objects.some((row) => keyOf(row.target) === key)) return;
    this.shell.panes.show('explorer');
    this.show('electrical');
    const row = [...this.shell.tree.querySelectorAll<HTMLElement>('button[data-object]')].find(
      (node) => node.dataset.object === key,
    );
    if (!row) return;
    for (
      let parent = row.parentElement;
      parent && parent !== this.shell.tree;
      parent = parent.parentElement
    )
      if (parent instanceof HTMLDetailsElement && parent.dataset.node !== key) {
        parent.open = true;
        if (parent.dataset.node) this.expansion.electrical.set(parent.dataset.node, true);
      }
    row.focus({ preventScroll: true });
    row.scrollIntoView({ block: 'nearest', inline: 'nearest' });
  }
  setLocked(locked: boolean) {
    this.locked = locked;
    if (locked || !this.reorder.enabled()) this.reorder.clear();
    for (const button of this.shell.tree.querySelectorAll<HTMLButtonElement>(
      'button[data-sheet],button[data-object],button[data-action="project.nets.edit"]',
    )) {
      button.disabled = locked;
      if (button.dataset.sheet) button.draggable = !locked && this.reorder.enabled();
    }
  }
  private paintMode() {
    this.shell.tree.setAttribute(
      'aria-label',
      this.mode === 'pages' ? 'Project pages' : 'Project electrical structure',
    );
    this.shell.tree.dataset.mode = this.mode;
    for (const button of this.shell.explorerModes.querySelectorAll<HTMLButtonElement>(
      'button[data-mode]',
    )) {
      button.setAttribute('aria-pressed', String(button.dataset.mode === this.mode));
    }
  }
  private captureExpansion() {
    for (const details of this.shell.tree.querySelectorAll<HTMLDetailsElement>(
      'details[data-node]',
    ))
      this.expansion[this.mode].set(details.dataset.node!, details.open);
  }
  private render() {
    if (!this.snapshot) return;
    const body = this.shell.tree;
    const scroll = body.scrollTop;
    const focused = body.contains(document.activeElement)
      ? (document.activeElement as HTMLElement)
      : null;
    const focusSelector = focused?.matches('button[data-sheet]')
      ? 'button[data-sheet]'
      : focused?.matches('button[data-object]')
        ? 'button[data-object]'
        : 'details[data-node]';
    const focusKey =
      focused?.dataset.sheet ??
      focused?.dataset.object ??
      focused?.closest<HTMLElement>('details[data-node]')?.dataset.node;
    this.captureExpansion();
    if (this.mode === 'pages')
      renderPageTree(
        body,
        this.snapshot,
        this.sheet,
        this.expansion.pages,
        this.locked,
        this.showSheet,
        this.sheetMenu,
        (event, document, folder) => {
          if (!this.locked) this.projectMenu(event, document, folder);
        },
      );
    else
      renderElectricalTree(
        body,
        this.snapshot,
        this.selection,
        this.choose,
        this.expansion.electrical,
        (event, target) => {
          if (!this.locked) this.electricalMenu(event, target);
        },
        () => {
          if (!this.locked) this.action('project.nets.edit');
        },
      );
    this.rendered();
    this.setLocked(this.locked);
    body.scrollTop = scroll;
    if (focusKey) {
      const target = [...body.querySelectorAll<HTMLElement>(focusSelector)].find(
        (node) => (node.dataset.sheet ?? node.dataset.object ?? node.dataset.node) === focusKey,
      );
      (target?.matches('details') ? target.querySelector<HTMLElement>('summary') : target)?.focus({
        preventScroll: true,
      });
    }
  }
}
