/** Object popup retains one real target/revision; commands use the shared dispatcher. */
import type { Context, Target } from '../bridge/types';
import { keyOf } from '../bridge/types';
import { element } from '../shared/controls/ui';
import { menuEntry } from './menu-entry';
import { electricalContextActions, selectionContextActions } from './electrical-context-actions';
import type { Shell } from './shell';
export class ElectricalContextMenu {
  private dialog = element('dialog', 'project-menu');
  private captured: Context | null = null;
  get capturedContext() {
    return this.dialog.open ? this.captured : null;
  }
  private key = '';
  private request = 0;
  private invoked = false;
  private origin: 'tree' | 'canvas' = 'tree';
  get active() {
    return this.dialog.open;
  }
  constructor(
    private owner: {
      shell: Shell;
      context: () => Context;
      choose: (target: Target, origin: 'tree' | 'canvas') => Promise<void>;
      blocked: () => boolean;
      label: (target: Target) => string;
      dispatch: (id: string, context: Context) => void;
      changed: () => void;
      status: (text: string, error?: boolean) => void;
    },
  ) {
    this.dialog.setAttribute('aria-label', 'Electrical object actions');
    this.dialog.dataset.focus = 'workspace';
    this.dialog.addEventListener('click', (event) => {
      if (event.target === this.dialog) this.dialog.close();
    });
    this.dialog.addEventListener('close', () => {
      if (this.dialog.open) return;
      this.request++;
      const row = [...owner.shell.tree.querySelectorAll<HTMLElement>('button[data-object]')].find(
        (node) => node.dataset.object === this.key,
      );
      if (!this.invoked)
        (this.origin === 'canvas' ? owner.shell.canvas : (row ?? owner.shell.canvas)).focus({
          preventScroll: true,
        });
      owner.changed();
    });
    this.dialog.addEventListener('keydown', (event) => {
      if (event.isComposing || (event.repeat && ['Enter', ' '].includes(event.key))) {
        event.preventDefault();
        return;
      }
      if (event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) return;
      if (!['ArrowDown', 'ArrowUp', 'Home', 'End'].includes(event.key)) return;
      event.preventDefault();
      event.stopPropagation();
      const rows = [...this.dialog.querySelectorAll<HTMLButtonElement>('button:not(:disabled)')];
      const at = rows.indexOf(document.activeElement as HTMLButtonElement);
      const next =
        event.key === 'Home'
          ? 0
          : event.key === 'End'
            ? rows.length - 1
            : (at + (event.key === 'ArrowDown' ? 1 : -1) + rows.length) % rows.length;
      rows[next]?.focus();
    });
    owner.shell.app.append(this.dialog);
  }
  async open(event: MouseEvent, target: Target, origin: 'tree' | 'canvas' = 'tree') {
    if (this.active) return;
    if (this.owner.blocked()) {
      this.owner.status('Finish or cancel the current edit before opening object actions.', true);
      return;
    }
    const request = ++this.request;
    const before = structuredClone(this.owner.context());
    const revision = JSON.stringify(before.revision);
    const group =
      before.selection.length > 1 && before.selection.some((item) => keyOf(item) === keyOf(target));
    if (!group) await this.owner.choose(target, origin);
    const context = this.owner.context();
    if (
      request !== this.request ||
      this.owner.blocked() ||
      JSON.stringify(context.revision) !== revision ||
      JSON.stringify(context.selection.map(keyOf).sort()) !==
        JSON.stringify((group ? before.selection : [target]).map(keyOf).sort())
    )
      return;
    const title = group ? `${context.selection.length} selected objects` : this.owner.label(target);
    this.show(
      event,
      context,
      origin,
      keyOf(target),
      group
        ? origin === 'tree'
          ? 'Electrical selection actions'
          : 'Drawing selection actions'
        : origin === 'tree'
          ? 'Electrical object actions'
          : target.kind === 'symbol'
            ? 'Symbol menu'
            : 'Drawing object actions',
      title,
      group ? context.selection.map(keyOf).join('\n') : `${title}\n${target.kind} · ${target.id}`,
      group ? selectionContextActions(origin) : electricalContextActions(target.kind, origin),
    );
  }
  openCanvas(event: MouseEvent) {
    if (this.active || this.owner.blocked()) return;
    const context = this.owner.context();
    if (!context.sheet) return;
    this.request++;
    this.show(event, context, 'canvas', '', 'Drawing canvas actions', 'Drawing actions', '', [
      ...selectionContextActions('canvas'),
      ['Sheet properties…', 'drawing.sheets.edit'],
    ]);
  }
  private show(
    event: MouseEvent,
    context: Context,
    origin: 'tree' | 'canvas',
    key: string,
    label: string,
    title: string,
    detail: string,
    actions: [string, string][],
  ) {
    const captured = structuredClone({ ...context, focus: origin });
    this.captured = captured;
    this.origin = origin;
    this.key = key;
    this.invoked = false;
    this.dialog.setAttribute('aria-label', label);
    const heading = element('strong', 'command-menu-heading', title);
    heading.title = detail;
    this.dialog.replaceChildren(
      heading,
      ...actions.map(([label, id]) => {
        const button = menuEntry(label, id);
        button.disabled = true;
        button.addEventListener('click', () => {
          if (button.disabled) return;
          this.invoked = true;
          this.dialog.close();
          this.owner.dispatch(id, captured);
        });
        return button;
      }),
    );
    this.dialog.showModal();
    this.owner.changed(); // Registry projections update availability, shortcuts and tooltip reasons.
    const box = this.dialog.getBoundingClientRect();
    this.dialog.style.left = `${Math.max(8, Math.min(event.clientX, innerWidth - box.width - 8))}px`;
    this.dialog.style.top = `${Math.max(8, Math.min(event.clientY, innerHeight - box.height - 8))}px`;
    this.dialog.querySelector<HTMLButtonElement>('button:not(:disabled)')?.focus();
  }
}
