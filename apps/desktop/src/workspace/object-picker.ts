import { selectionPickPoints } from './selection-pick-point';
/** Renderer-local, revision-captured picking. Preview never commits selection or connectivity. */
import { keyOf, type Context, type Reply, type SceneRow, type Target } from '../bridge/types';
import { element } from '../shared/controls/ui';
import type { Shell } from './shell';
type Point = { clientX: number; clientY: number };
type Proposal = {
  stamp: string;
  context: Context;
  rows: SceneRow[];
  point: Point;
  anchor?: string;
  expected?: Context;
};
/** Hit order is visual stacking order; repeated glyphs resolve to one stable identity. */
export function pickRows(keys: string[], rows: SceneRow[], view: string | null): SceneRow[] {
  const candidates = new Map(
    rows.filter((row) => row.view === view).map((row) => [keyOf(row.target), row]),
  );
  return [...new Set(keys)].flatMap((key) => (candidates.has(key) ? [candidates.get(key)!] : []));
}
function candidateLabel(row: SceneRow) {
  if (row.target.kind !== 'route') return row.label || row.target.kind;
  const heading = row.route_wire_number ? `Wire ${row.route_wire_number}` : 'Wire';
  const cable = [row.route_cable, row.route_core_mark && `core ${row.route_core_mark}`]
    .filter(Boolean)
    .join(' · ');
  const ends = (row.route_terminals ?? [null, null]).map((end) => end ?? 'Free end');
  return [heading, cable, ends.join(' ↔ ')].filter(Boolean).join(' · ');
}

export class ObjectPicker {
  private dialog = element('dialog', 'project-menu object-picker');
  private pointer: Point | null = null;
  private pointerStamp = '';
  private menu: Proposal | null = null;
  private staged: Proposal | null = null;
  private opened: Proposal | null = null;
  private menuInvocation = false;
  private invoked = false;
  get active() {
    return this.dialog.open;
  }
  constructor(
    private owner: {
      shell: Shell;
      context: () => Context;
      rows: () => SceneRow[];
      blocked: () => boolean;
      preview: (target: Target | null) => void;
      choose: (
        target: Target,
        add: boolean,
        expected: Context,
        baseline: Target[],
      ) => Promise<void>;
      changed: () => void;
      status: (text: string, error?: boolean) => void;
    },
  ) {
    const svg = owner.shell.svg;
    svg.addEventListener('pointermove', (event) => {
      if (owner.blocked()) return;
      this.pointerStamp = this.stamp();
      this.pointer = { clientX: event.clientX, clientY: event.clientY };
      this.menu = null;
    });
    this.dialog.setAttribute('aria-label', 'Select other drawing object');
    this.dialog.dataset.focus = 'workspace';
    this.dialog.addEventListener('click', (event) => {
      if (event.target === this.dialog) this.dialog.close();
    });
    this.dialog.addEventListener('close', () => {
      if (this.dialog.open) return;
      this.opened = null;
      this.owner.preview(null);
      if (!this.invoked) owner.shell.canvas.focus({ preventScroll: true });
      owner.changed();
    });
    this.dialog.addEventListener('keydown', (event) => {
      if (event.isComposing || (event.repeat && ['Enter', ' '].includes(event.key))) {
        event.preventDefault();
        return;
      }
      if (!['ArrowUp', 'ArrowDown', 'Home', 'End'].includes(event.key)) return;
      event.preventDefault();
      event.stopPropagation();
      const buttons = [
        ...this.dialog.querySelectorAll<HTMLButtonElement>('button[data-candidate]'),
      ];
      const at = buttons.indexOf(document.activeElement as HTMLButtonElement);
      const next =
        event.key === 'Home'
          ? 0
          : event.key === 'End'
            ? buttons.length - 1
            : (at + (event.key === 'ArrowDown' ? 1 : -1) + buttons.length) % buttons.length;
      buttons[next]?.focus();
    });
    window.addEventListener('blur', () => {
      if (this.active) this.dialog.close();
    });
    owner.shell.app.append(this.dialog);
  }
  private stamp() {
    const { revision, view, sheet } = this.owner.context();
    const rect = this.owner.shell.svg.getBoundingClientRect();
    return JSON.stringify([
      revision,
      view,
      sheet,
      this.owner.shell.svg.getAttribute('viewBox'),
      rect.x,
      rect.y,
      rect.width,
      rect.height,
    ]);
  }
  private capture(point: Point): Proposal | null {
    const svg = this.owner.shell.svg;
    const hits = document.elementsFromPoint(point.clientX, point.clientY);
    if (!hits[0] || !svg.contains(hits[0])) return null;
    const keys = hits
      .filter((hit) => svg.contains(hit))
      .flatMap((hit) => {
        const key = hit.closest<SVGElement>('[data-object]')?.dataset.object;
        return key ? [key] : [];
      });
    const context = structuredClone(this.owner.context());
    return {
      stamp: this.stamp(),
      context,
      rows: pickRows(keys, this.owner.rows(), context.view),
      point,
    };
  }
  private valid(proposal: Proposal) {
    const selection = this.owner.context().selection;
    return (
      proposal.stamp === this.stamp() &&
      (!proposal.expected ||
        this.selectionKey(selection) === this.selectionKey(proposal.expected.selection)) &&
      (!proposal.anchor || (selection.length === 1 && keyOf(selection[0]) === proposal.anchor))
    );
  }
  private selectionKey(targets: Target[]) {
    return JSON.stringify(targets.map(keyOf).sort());
  }
  private selected(context: Context): string | null {
    if (context.selection.length !== 1) return null;
    const key = keyOf(context.selection[0]);
    return this.owner.rows().some((row) => keyOf(row.target) === key && row.view === context.view)
      ? key
      : null;
  }
  private captureSelection(context: Context): Proposal | null {
    const key = this.selected(context);
    if (!key) return null;
    const group = [
      ...this.owner.shell.svg.querySelectorAll<SVGGraphicsElement>('[data-object]'),
    ].find((node) => node.dataset.object === key);
    if (!group) return null;
    let best: Proposal | null = null;
    const visited = new Set<string>();
    for (const point of selectionPickPoints(group)) {
      const at = `${point.clientX},${point.clientY}`;
      if (visited.has(at)) continue;
      visited.add(at);
      const proposal = this.capture(point);
      if (!proposal?.rows.some((row) => keyOf(row.target) === key)) continue;
      if (!best || proposal.rows.length > best.rows.length) best = { ...proposal, anchor: key };
    }
    return best;
  }
  contextAt(event: MouseEvent) {
    if (this.owner.blocked()) {
      this.menu = null;
      return;
    }
    if (!event.target) {
      this.menu = this.selected(this.owner.context())
        ? this.captureSelection(this.owner.context())
        : this.pointer && this.pointerStamp === this.stamp()
          ? this.capture(this.pointer)
          : null;
      return;
    }
    this.pointer = { clientX: event.clientX, clientY: event.clientY };
    this.pointerStamp = this.stamp();
    this.menu = this.capture(this.pointer);
  }
  fromMenu() {
    this.menuInvocation = true;
  }
  prepare(context: Context): boolean {
    const menu = this.menuInvocation;
    this.menuInvocation = false;
    this.staged = null;
    if (this.owner.blocked()) return false;
    const proposal = menu
      ? this.menu
      : this.selected(context)
        ? this.captureSelection(context)
        : this.pointer && this.pointerStamp === this.stamp()
          ? this.capture(this.pointer)
          : null;
    if (
      !proposal ||
      !this.valid(proposal) ||
      !proposal.rows.length ||
      JSON.stringify([proposal.context.revision, proposal.context.view, proposal.context.sheet]) !==
        JSON.stringify([context.revision, context.view, context.sheet])
    ) {
      this.owner.status(
        'Select one visible drawing object or point at an overlap, then choose Select other. Reopen the menu if the view changed.',
        true,
      );
      return false;
    }
    this.staged = structuredClone({ ...proposal, expected: context });
    return true;
  }
  finishRequest() {
    this.staged = null;
  }
  sync() {
    if (this.active && this.opened && !this.valid(this.opened)) this.dialog.close();
  }
  open(reply: NonNullable<Reply['object_pick']>) {
    const proposal = this.staged;
    this.staged = null;
    if (
      !proposal ||
      this.owner.blocked() ||
      !this.valid(proposal) ||
      JSON.stringify([reply.revision, reply.view, reply.sheet]) !==
        JSON.stringify([
          proposal.context.revision,
          proposal.context.view,
          proposal.context.sheet ?? null,
        ])
    )
      return;
    this.opened = proposal;
    this.invoked = false;
    this.dialog.replaceChildren(
      element('strong', 'command-menu-heading', `Select other · ${proposal.rows.length} objects`),
    );
    const addLabel = element('label', 'picker-add');
    const add = element('input');
    add.type = 'checkbox';
    add.setAttribute('aria-label', 'Add to selection');
    add.setAttribute(
      'aria-description',
      `Keep the ${proposal.context.selection.length} originally selected objects.`,
    );
    addLabel.title =
      'Keep the selection captured before opening the object menu. Shift-click or Shift+Enter also adds.';
    addLabel.append(
      add,
      element('span', '', `Add to selection (${proposal.context.selection.length})`),
    );
    const labels = proposal.rows.map(candidateLabel);
    proposal.rows.forEach((row, index) => {
      const name = labels[index];
      const label =
        row.target.kind === 'route' && labels.indexOf(name) !== labels.lastIndexOf(name)
          ? `${name} · ${index + 1}`
          : name;
      const button = element('button', 'object-picker-row', label);
      button.type = 'button';
      button.dataset.candidate = keyOf(row.target);
      button.title = label;
      button.append(element('small', '', row.target.kind));
      button.setAttribute(
        'aria-label',
        `${label}, ${row.target.kind}, ${index + 1} of ${proposal.rows.length}`,
      );
      const preview = () => {
        if (this.active && this.opened === proposal) this.owner.preview(row.target);
      };
      button.addEventListener('pointerenter', preview);
      button.addEventListener('focus', preview);
      const activate = (extend: boolean) => {
        if (!this.active || this.opened !== proposal) return;
        if (!this.valid(proposal)) {
          this.dialog.close();
          return;
        }
        this.invoked = true;
        this.dialog.close();
        // Closing releases this dialog's lock before the selection owner validates the capture.
        if (!this.owner.blocked())
          void this.owner.choose(
            row.target,
            extend,
            proposal.expected!,
            proposal.context.selection,
          );
      };
      button.addEventListener('click', (event) => activate(add.checked || !!event.shiftKey));
      button.addEventListener('keydown', (event) => {
        if (
          !event.shiftKey ||
          event.altKey ||
          event.ctrlKey ||
          event.metaKey ||
          !['Enter', ' '].includes(event.key)
        )
          return;
        event.preventDefault();
        event.stopPropagation();
        if (!event.isComposing && !event.repeat) activate(true);
      });
      this.dialog.append(button);
    });
    this.dialog.append(addLabel);
    const cancel = element('button', '', 'Cancel');
    cancel.type = 'button';
    cancel.addEventListener('focus', () => this.owner.preview(null));
    cancel.addEventListener('click', () => this.dialog.close());
    this.dialog.append(cancel);
    this.dialog.showModal();
    this.owner.changed();
    const box = this.dialog.getBoundingClientRect();
    this.dialog.style.left = `${Math.max(8, Math.min(proposal.point.clientX + 12, innerWidth - box.width - 8))}px`;
    this.dialog.style.top = `${Math.max(8, Math.min(proposal.point.clientY + 12, innerHeight - box.height - 8))}px`;
    this.dialog.querySelector<HTMLButtonElement>('button')?.focus();
  }
}
