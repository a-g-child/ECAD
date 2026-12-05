import { AutomaticPreview } from '../../shared/tools/automatic-preview';
/** Explicit all-view electrical review. The core retains the complete validated proposal. */
import type { Reply, TerminationRow } from '../../bridge/types';
import { element } from '../../shared/controls/ui';
import { dialogFrame } from '../../shared/controls/dialog-frame';
import { send, inputId, errorText } from '../../bridge/transport';
import { paintAdoptionScene } from './symbol-adoption-scene';
export class TerminationTool {
  private dialog = element('dialog', 'settings-dialog');
  private end = element('select', 'property-input');
  private terminal = element('select', 'property-input');
  private current = element('p', 'settings-note');
  private routes = element('div', 'settings-form');
  private error = element('p', 'settings-error');
  private summary = element('p', 'settings-note');
  private automatic = new AutomaticPreview(
    (current) => this.preview(current),
    (error) => {
      this.token = null;
      this.error.textContent = errorText(error);
    },
    () => this.controls(),
  );
  private applyButton = element('button', 'plain', 'Apply endpoint change');
  private cancelButton = element('button', 'plain', 'Cancel');
  private row: TerminationRow | null = null;
  private token: string | null = null;
  private pending = false;
  private mappings: { route: string; input: HTMLSelectElement; scene: SVGSVGElement }[] = [];
  get active() {
    return this.row !== null;
  }
  constructor(
    private owner: {
      apply: (reply: Reply) => Promise<void>;
      controls: () => void;
      status: (message: string, error?: boolean) => void;
    },
  ) {
    this.dialog.setAttribute('aria-label', 'Review wire endpoints');
    this.end.setAttribute('aria-label', 'Conductor end');
    this.terminal.setAttribute('aria-label', 'Target terminal');
    for (const end of ['A', 'B']) {
      const option = element('option', '', `End ${end}`);
      option.value = end;
      this.end.append(option);
    }
    this.end.addEventListener('change', () => this.populate());
    this.terminal.addEventListener('change', () => this.routeFields(false));
    this.applyButton.addEventListener('click', () => void this.work(() => this.commit()));
    this.cancelButton.addEventListener('click', () => void this.work(() => this.cancel()));
    this.dialog.addEventListener('cancel', (e) => {
      e.preventDefault();
      if (!this.pending) void this.work(() => this.cancel());
    });
    const actions = element('div', 'settings-actions');
    actions.append(this.applyButton, this.cancelButton);
    this.error.setAttribute('role', 'alert');
    this.dialog.append(
      element('h2', '', 'Review wire endpoints'),
      this.current,
      this.end,
      this.terminal,
      element(
        'p',
        'settings-note',
        'Before geometry is grey; proposed geometry is green. This changes the electrical conductor. Resolve every route, including views without an open sheet. Existing anchors are retained; crossings and coincident geometry never create connections.',
      ),
      this.routes,
      this.summary,
      this.error,
      actions,
    );
    dialogFrame(this.dialog, 'endpoints', this.applyButton, this.cancelButton);
    document.body.append(this.dialog);
  }
  begin(row: TerminationRow) {
    this.row = row;
    this.end.value = row.endpoints[0] !== null && row.endpoints[1] === null ? 'B' : 'A';
    this.populate();
    this.dialog.showModal();
    this.owner.controls();
  }
  private label(id: string | null) {
    return id ? (this.row!.terminals.find((t) => t.id === id)?.label ?? id) : 'Free end';
  }
  private populate() {
    if (!this.row) return;
    this.current.textContent = `Conductor ${this.row.conductor} · A: ${this.label(this.row.endpoints[0])} · B: ${this.label(this.row.endpoints[1])}`;
    this.terminal.replaceChildren();
    const free = element('option', '', 'Disconnect · free end');
    free.value = '';
    this.terminal.append(free);
    for (const terminal of this.row.terminals) {
      const option = element('option', '', terminal.label);
      option.value = terminal.id;
      this.terminal.append(option);
    }
    this.terminal.value = this.row.endpoints[this.end.value === 'A' ? 0 : 1] ?? '';
    this.routeFields(true);
  }
  private invalidate() {
    this.token = null;
    this.summary.textContent = '';
    this.automatic.refresh();
    for (const m of this.mappings) {
      const route = this.row?.routes.find((r) => r.id === m.route);
      if (route) paintAdoptionScene(m.scene, [{ ...route.before, colour: 'var(--muted)' }]);
    }
    this.error.textContent = '';
    this.controls();
  }
  private routeFields(preserve: boolean) {
    if (!this.row) return;
    this.invalidate();
    this.mappings = [];
    this.routes.replaceChildren();
    for (const route of this.row.routes) {
      const field = element('fieldset');
      field.append(
        element('legend', 'settings-note', route.label),
        element(
          'p',
          'settings-note',
          route.sheets.join(' / ') || 'No sheet currently places this view',
        ),
      );
      const input = element('select', 'property-input');
      input.dataset.route = route.id;
      input.setAttribute('aria-label', `Route disposition for ${route.label}`);
      const blank = element('option', '', 'Choose a route disposition');
      blank.value = '';
      input.append(blank);
      if (!this.terminal.value) {
        const free = element('option', '', 'Keep geometry · free endpoint');
        free.value = 'free';
        input.append(free);
      }
      for (const anchor of route.choices.filter((a) => a.terminal === this.terminal.value)) {
        const option = element('option', '', `Reconnect to ${anchor.label}`);
        option.value = `anchor:${anchor.id}`;
        input.append(option);
      }
      const remove = element('option', '', 'Remove route from this view');
      remove.value = 'remove';
      input.append(remove);
      if (preserve) {
        const anchor = route.anchors[this.end.value === 'A' ? 0 : 1];
        input.value = anchor ? `anchor:${anchor}` : 'free';
      }
      input.addEventListener('change', () => this.invalidate());
      const scene = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
      scene.setAttribute('role', 'img');
      scene.setAttribute('aria-label', `Before and proposed route on ${route.label}`);
      scene.classList.add('symbol-adoption-scene');
      paintAdoptionScene(scene, [{ ...route.before, colour: 'var(--muted)' }]);
      field.append(input, scene);
      this.routes.append(field);
      this.mappings.push({ route: route.id, input, scene });
    }
    if (!this.row.routes.length)
      this.routes.append(
        element(
          'p',
          'settings-note',
          'This conductor has no drawing routes. Only its electrical endpoint will change.',
        ),
      );
    this.controls();
  }
  private controls() {
    this.dialog.setAttribute('aria-busy', String(this.automatic.busy));
    for (const input of [this.end, this.terminal, ...this.mappings.map((m) => m.input)])
      input.disabled = this.pending;
    this.applyButton.disabled = this.pending || !this.token;
    this.cancelButton.disabled = this.pending;
  }
  private async preview(current: () => boolean) {
    if (!this.row) return;
    this.token = null;
    if (this.mappings.some((mapping) => !mapping.input.value))
      throw new Error('Choose a disposition for each route to review the endpoint change.');
    const reply = await send({
      type: 'termination',
      request: {
        operation: 'preview',
        review: this.row.review,
        end: this.end.value,
        terminal: this.terminal.value || null,
        routes: this.mappings.map((m) => ({
          route: m.route,
          disposition: m.input.value.startsWith('anchor:') ? 'anchor' : m.input.value,
          anchor: m.input.value.startsWith('anchor:') ? m.input.value.slice(7) : null,
        })),
      },
    });
    if (!current()) return;
    if (!reply.termination?.token) throw new Error('Missing complete endpoint preview');
    this.token = reply.termination.token;
    let removed = 0;
    for (const mapping of this.mappings) {
      const route = reply.termination.routes.find((r) => r.id === mapping.route)!;
      if (route.removed) removed++;
      paintAdoptionScene(mapping.scene, [
        { ...route.before, colour: 'var(--muted)' },
        ...(route.after ? [{ ...route.after, colour: 'var(--accent)' }] : []),
      ]);
    }
    this.summary.textContent = `End ${this.end.value}: ${this.label(this.row.endpoints[this.end.value === 'A' ? 0 : 1])} → ${this.label(this.terminal.value || null)}. ${this.mappings.length} route(s) reviewed; ${removed} removed. Apply commits one undo operation.`;
  }
  private async commit() {
    if (!this.token) return;
    const reply = await send({
      type: 'termination',
      request: { operation: 'commit', token: this.token, input: inputId() },
    });
    this.clear();
    await this.owner.apply(reply);
    this.owner.status('Wire endpoint updated');
  }
  private async cancel() {
    this.automatic.reset();
    await this.automatic.drain();
    if (!this.row) return;
    await send({
      type: 'termination',
      request: { operation: 'cancel', review: this.row.review, input: inputId() },
    });
    this.clear();
    this.owner.controls();
    this.owner.status('Wire endpoint review cancelled');
  }
  private async work(operation: () => Promise<void>) {
    if (this.pending) return;
    this.pending = true;
    this.error.textContent = '';
    this.controls();
    try {
      await operation();
    } catch (e) {
      this.token = null;
      this.error.textContent = errorText(e);
    } finally {
      this.pending = false;
      this.controls();
    }
  }
  key(event: KeyboardEvent) {
    if (!this.active || event.isComposing) return false;
    if (event.key === 'Escape' && !this.pending) {
      event.preventDefault();
      void this.work(() => this.cancel());
    }
    return true;
  }
  clear() {
    this.automatic.reset();
    this.row = null;
    this.token = null;
    this.dialog.close();
  }
}
