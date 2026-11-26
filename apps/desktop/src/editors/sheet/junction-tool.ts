import { AutomaticPreview } from '../../shared/tools/automatic-preview';
/** Captured electrical fan-out; geometry changes require explicit all-view removal approvals. */
import type { JunctionRow, Reply } from '../../bridge/types';
import { propertySection } from '../../shared/controls/property-sections';
import { element } from '../../shared/controls/ui';
import { dialogFrame } from '../../shared/controls/dialog-frame';
import { send, inputId, errorText } from '../../bridge/transport';
export class JunctionTool {
  private dialog = element('dialog', 'settings-dialog junction-dialog');
  private kind = element('select', 'property-input');
  private name = element('input', 'property-input');
  private terminal = element('input', 'property-input');
  private scope = element('select', 'property-input');
  private ends = element('div', 'settings-form');
  private routes = element('div', 'settings-form');
  private affected = element('section');
  private details = propertySection('Operation details');
  private identifiers = element('dl', 'junction-identifiers');
  private wireLabels = new Map<string, string>();
  private note = element('p', 'settings-note');
  private error = element('p', 'settings-error');
  private applyButton = element('button', 'plain', 'Create junction or splice');
  private cancelButton = element('button', 'plain', 'Cancel');
  private row: JunctionRow | null = null;
  private token: string | null = null;
  private pending = false;
  private composing = false;
  private endInputs = new Map<string, HTMLInputElement>();
  private routeInputs = new Map<string, HTMLInputElement>();
  private automatic = new AutomaticPreview(
    (current) => this.preview(current),
    (error) => {
      this.token = null;
      this.note.textContent = '';
      this.error.textContent = errorText(error);
    },
    () => this.controls(),
  );
  constructor(
    private owner: {
      apply: (reply: Reply) => Promise<void>;
      controls: () => void;
      status: (message: string, error?: boolean) => void;
    },
  ) {
    this.dialog.setAttribute('aria-label', 'Create junction or splice');
    for (const [value, label] of [
      ['junction', 'Junction'],
      ['splice', 'Physical splice'],
    ]) {
      const option = element('option', '', label);
      option.value = value;
      this.kind.append(option);
    }
    const form = element('div', 'settings-form');
    for (const [label, control] of [
      ['Connection kind', this.kind],
      ['Designation', this.name],
      ['Terminal number', this.terminal],
      ['Subsystem', this.scope],
    ] as const) {
      control.setAttribute('aria-label', label);
      const field = element('label', 'settings-field');
      field.append(element('span', '', label), control);
      form.append(field);
      control.addEventListener('input', () => this.edited());
    }
    this.error.setAttribute('role', 'alert');
    this.applyButton.addEventListener('click', () => void this.work(() => this.commit()));
    this.cancelButton.addEventListener('click', () => void this.work(() => this.cancel()));
    this.dialog.addEventListener('compositionstart', () => {
      this.composing = true;
      this.token = null;
      this.automatic.reset();
      this.controls();
    });
    this.dialog.addEventListener('compositionend', () => {
      this.composing = false;
      this.edited();
    });
    this.dialog.addEventListener('cancel', (event) => {
      event.preventDefault();
      if (!this.pending && !this.composing) void this.work(() => this.cancel());
    });
    const actions = element('div', 'settings-actions');
    actions.append(this.applyButton, this.cancelButton);
    this.details.append(this.identifiers);
    this.affected.append(
      element('h3', '', 'Affected drawing routes'),
      element(
        'p',
        'settings-note',
        'Approve each route to remove. Redraw it after placing the symbol.',
      ),
      this.routes,
    );
    this.dialog.append(
      element('h2', '', 'Create junction or splice'),
      form,
      this.ends,
      this.affected,
      this.note,
      this.details,
      this.error,
      actions,
    );
    dialogFrame(this.dialog, 'junction', this.applyButton, this.cancelButton);
    document.body.append(this.dialog);
  }
  get active() {
    return this.row !== null;
  }
  begin(row: JunctionRow) {
    this.automatic.reset();
    this.row = row;
    this.token = null;
    this.composing = false;
    this.kind.value = 'junction';
    this.name.value = 'J1';
    this.terminal.value = '1';
    this.error.textContent = '';
    this.details.open = false;
    this.identifiers.replaceChildren();
    const identify = (label: string, id: string) =>
      this.identifiers.append(element('dt', '', label), element('dd', '', id));
    identify('Device', row.device);
    identify('Terminal', row.terminal);
    this.scope.replaceChildren(new Option('Project root', ''));
    const scopeCounts = new Map<string, number>();
    for (const scope of row.subsystems) {
      const suffix = ` · ${scope.id}`;
      const name = scope.label.endsWith(suffix)
        ? scope.label.slice(0, -suffix.length)
        : scope.label;
      const count = (scopeCounts.get(name) ?? 0) + 1;
      scopeCounts.set(name, count);
      const label = count > 1 ? `${name} (${count})` : name;
      this.scope.append(new Option(label, scope.id));
      identify(label, scope.id);
    }
    this.wireLabels.clear();
    const names = new Map<string, number>();
    this.endInputs.clear();
    this.ends.replaceChildren();
    if (row.ends.length) this.ends.append(element('h3', '', 'Free wire ends'));
    for (const end of row.ends) {
      if (!this.wireLabels.has(end.conductor)) {
        const name = end.label.replace(/ · end [AB]$/, '');
        const count = (names.get(name) ?? 0) + 1;
        names.set(name, count);
        const label = name === 'Unnumbered wire' || count > 1 ? `${name} (${count})` : name;
        this.wireLabels.set(end.conductor, label);
        identify(label, end.conductor);
      }
      const input = element('input');
      input.type = 'checkbox';
      input.value = `${end.conductor}:${end.end}`;
      input.dataset.blocked = end.blocked ? 'true' : 'false';
      const field = element('label', 'settings-field');
      field.append(
        input,
        element(
          'span',
          '',
          `${this.wireLabels.get(end.conductor)} · end ${end.end.toUpperCase()}${end.blocked ? ` · ${end.blocked}` : ''}`,
        ),
      );
      input.addEventListener('change', () => {
        this.edited();
        this.renderRoutes();
        this.controls();
      });
      this.endInputs.set(`${end.conductor}:${end.end}`, input);
      this.ends.append(field);
    }
    for (const [index, route] of row.routes.entries())
      identify(`Route ${index + 1} · ${route.view_label}`, route.id);
    this.renderRoutes();
    this.edited();
    this.dialog.showModal();
    this.controls();
    this.owner.controls();
  }
  private selectedEnds() {
    return (
      this.row?.ends.filter((end) => this.endInputs.get(`${end.conductor}:${end.end}`)?.checked) ??
      []
    );
  }
  private renderRoutes() {
    const selected = new Set(this.selectedEnds().map((end) => end.conductor));
    const retained = new Set(
      [...this.routeInputs].filter(([, input]) => input.checked).map(([id]) => id),
    );
    this.routes.replaceChildren();
    this.routeInputs.clear();
    for (const [index, route] of (this.row?.routes ?? []).entries()) {
      if (!selected.has(route.conductor)) continue;
      const input = element('input');
      input.type = 'checkbox';
      input.checked = retained.has(route.id);
      input.value = route.id;
      const field = element('label', 'settings-field');
      field.append(
        input,
        element(
          'span',
          '',
          `Remove route ${index + 1} · ${this.wireLabels.get(route.conductor)} · ${route.view_label}`,
        ),
      );
      input.addEventListener('change', () => this.edited());
      this.routeInputs.set(route.id, input);
      this.routes.append(field);
    }
    this.affected.hidden = this.routeInputs.size === 0;
  }
  private edited() {
    this.token = null;
    this.error.textContent = '';
    this.note.textContent = 'Checking the updated connection…';
    if (this.row && !this.composing) this.automatic.refresh();
    this.controls();
  }
  private async preview(current: () => boolean) {
    if (!this.row || this.composing) return;
    if (!current()) return;
    this.token = null;
    const review = this.row.review;
    const reply = await send({
      type: 'junction',
      request: {
        operation: 'preview',
        review,
        options: {
          kind: this.kind.value,
          designation: this.name.value,
          terminal_number: this.terminal.value,
          subsystem: this.scope.value || null,
          ends: this.selectedEnds().map(({ conductor, end }) => ({ conductor, end })),
          remove_routes: [...this.routeInputs]
            .filter(([, input]) => input.checked)
            .map(([id]) => id),
        },
      },
    });
    if (!current()) return;
    if (this.row?.review !== review) return;
    if (!reply.junction || reply.junction.review !== review)
      throw new Error('No matching creation proposal returned');
    this.row = reply.junction;
    this.token = this.row.token;
    const count = this.selectedEnds().length;
    this.note.textContent = count
      ? `Connect ${count} wire ${count === 1 ? 'end' : 'ends'} to ${this.name.value}, terminal ${this.terminal.value}. Place the symbol separately.`
      : `Create ${this.name.value} with an unconnected terminal. You can place the symbol and connect wires later.`;
  }
  private async commit() {
    await this.automatic.drain();
    if (!this.row || !this.token || this.composing) return;
    const review = this.row.review;
    const token = this.token;
    this.token = null;
    const reply = await send({
      type: 'junction',
      request: { operation: 'commit', token, input: inputId() },
    });
    if (this.row?.review !== review) return;
    this.clear();
    await this.owner.apply(reply);
  }
  private async cancel() {
    this.automatic.reset();
    await this.automatic.drain();
    if (!this.row) return;
    const review = this.row.review;
    const reply = await send({
      type: 'junction',
      request: { operation: 'cancel', review, input: inputId() },
    });
    if (this.row?.review !== review) return;
    this.clear();
    await this.owner.apply(reply);
  }
  private controls() {
    this.dialog.setAttribute('aria-busy', String(this.automatic.busy));
    for (const input of [
      this.kind,
      this.name,
      this.terminal,
      this.scope,
      ...this.routeInputs.values(),
    ])
      input.disabled = this.pending;
    for (const input of this.endInputs.values())
      input.disabled = this.pending || input.dataset.blocked === 'true';
    this.applyButton.disabled =
      this.pending || this.composing || (!this.token && !this.automatic.busy);
    this.cancelButton.disabled = this.pending || this.composing;
  }
  private async work(operation: () => Promise<void>) {
    if (this.pending || this.composing) return;
    this.pending = true;
    this.controls();
    try {
      this.error.textContent = '';
      await operation();
    } catch (error) {
      this.error.textContent = errorText(error);
      this.owner.status(errorText(error), true);
    } finally {
      this.pending = false;
      this.controls();
      this.owner.controls();
    }
  }
  clear() {
    this.automatic.reset();
    this.row = null;
    this.token = null;
    this.composing = false;
    if (this.dialog.open) this.dialog.close();
    this.owner.controls();
  }
  key(event: KeyboardEvent) {
    if (
      !this.active ||
      this.pending ||
      this.composing ||
      event.isComposing ||
      event.key !== 'Escape'
    )
      return false;
    event.preventDefault();
    void this.work(() => this.cancel());
    return true;
  }
}
