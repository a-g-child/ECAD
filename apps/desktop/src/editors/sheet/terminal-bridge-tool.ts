import { AutomaticPreview } from '../../shared/tools/automatic-preview';
/** Captured installed-bridge membership; all edits share the core's closed review protocol. */
import type { TerminalBridgeRow, Reply } from '../../bridge/types';
import { element } from '../../shared/controls/ui';
import { dialogFrame } from '../../shared/controls/dialog-frame';
import { send, inputId, errorText } from '../../bridge/transport';
export class TerminalBridgeTool {
  private dialog = element('dialog', 'settings-dialog');
  private bridge = element('select', 'property-input');
  private scope = element('select', 'property-input');
  private members = element('div', 'settings-form');
  private before = element('p', 'settings-note');
  private note = element('p', 'settings-note');
  private error = element('p', 'settings-error');
  private removeButton = element('button', 'plain', 'Remove bridge');
  private applyButton = element('button', 'plain', 'Apply bridge change');
  private cancelButton = element('button', 'plain', 'Cancel');
  private inputs = new Map<string, HTMLInputElement>();
  private row: TerminalBridgeRow | null = null;
  private token: string | null = null;
  private pending = false;
  private composing = false;
  private automatic = new AutomaticPreview(
    (current) => this.preview(false, current),
    (error) => {
      this.token = null;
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
    this.dialog.setAttribute('aria-label', 'Terminal bridges');
    const form = element('div', 'settings-form');
    for (const [label, control] of [
      ['Installed bridge', this.bridge],
      ['Bridge scope', this.scope],
    ] as const) {
      control.setAttribute('aria-label', label);
      const field = element('label', 'settings-field');
      field.append(element('span', '', label), control);
      form.append(field);
    }
    this.bridge.addEventListener('change', () => this.choose());
    this.scope.addEventListener('change', () => {
      this.renderMembers(new Set());
      this.edited();
    });
    this.removeButton.addEventListener(
      'click',
      () =>
        void this.work(async () => {
          this.automatic.reset();
          await this.automatic.drain();
          await this.preview(true);
          await this.commit();
        }),
    );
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
    this.error.setAttribute('role', 'alert');
    const actions = element('div', 'settings-actions');
    actions.append(this.removeButton, this.applyButton, this.cancelButton);
    this.dialog.append(
      element('h2', '', 'Terminal bridges'),
      element(
        'p',
        'settings-note',
        'Choose the real terminals joined by this installed bridge. Wires, their end attachments and drawing routes keep their existing identities and geometry.',
      ),
      form,
      this.before,
      this.members,
      this.note,
      this.error,
      actions,
    );
    dialogFrame(this.dialog, 'bridge', this.applyButton, this.cancelButton);
    document.body.append(this.dialog);
  }
  get active() {
    return this.row !== null;
  }
  begin(row: TerminalBridgeRow) {
    this.row = row;
    this.token = null;
    this.composing = false;
    this.error.textContent = '';
    this.bridge.replaceChildren();
    for (const item of [
      { id: row.new_id, label: 'New bridge' },
      ...row.bridges.map((b) => ({
        id: b.id,
        label: `Bridge ${b.id}${b.pinned ? ' · source-owned' : ''}`,
      })),
    ]) {
      const option = element('option', '', item.label);
      option.value = item.id;
      this.bridge.append(option);
    }
    this.scope.replaceChildren();
    for (const item of [{ id: '', label: 'Project root' }, ...row.scopes]) {
      const option = element('option', '', item.label);
      option.value = item.id;
      this.scope.append(option);
    }
    this.choose();
    this.dialog.showModal();
    this.owner.controls();
  }
  private selected() {
    return this.row?.bridges.find((b) => b.id === this.bridge.value);
  }
  private choose() {
    const old = this.selected();
    this.scope.value = old?.subsystem ?? '';
    this.before.textContent = old
      ? `Installed bridge ${old.id} · ${old.terminals.length} terminals${old.pinned ? ' · Make local or adopt a revision to change source-owned structure' : ''}`
      : 'New installed bridge';
    this.renderMembers(new Set(old?.terminals ?? []));
    this.edited();
  }
  private renderMembers(selected: Set<string>) {
    this.members.replaceChildren();
    this.inputs.clear();
    const scope = this.scope.value || null;
    for (const t of this.row?.terminals ?? []) {
      if (t.subsystem !== scope) continue;
      const input = element('input');
      input.type = 'checkbox';
      input.checked = selected.has(t.id);
      input.dataset.allowed = String(t.allowed);
      input.setAttribute('aria-label', `Bridge terminal ${t.id}`);
      const label = element('label', 'settings-field');
      label.append(
        input,
        element('span', '', `${t.label}${t.allowed ? '' : ' · private pinned terminal'}`),
      );
      input.addEventListener('change', () => this.edited());
      this.members.append(label);
      this.inputs.set(t.id, input);
    }
    if (!this.inputs.size)
      this.members.append(element('p', 'settings-note', 'No real terminals in this scope.'));
  }
  private edited() {
    this.token = null;
    this.note.textContent = 'Checking the updated terminal membership…';
    this.error.textContent = '';
    if (this.row && !this.composing) this.automatic.refresh();
    this.controls();
  }
  private names(ids: string[]) {
    return ids.map((id) => this.row?.terminals.find((t) => t.id === id)?.label ?? id).join('; ');
  }
  private async preview(remove: boolean, current: () => boolean = () => true) {
    if (!this.row || this.composing) return;
    if (!current()) return;
    this.token = null;
    const review = this.row.review;
    const edit = remove
      ? { kind: 'remove', id: this.bridge.value }
      : {
          kind: 'upsert',
          id: this.bridge.value,
          subsystem: this.scope.value || null,
          terminals: [...this.inputs].filter(([, i]) => i.checked).map(([id]) => id),
        };
    const reply = await send({
      type: 'terminal_bridges',
      request: { operation: 'preview', review, edit },
    });
    if (!current()) return;
    if (this.row?.review !== review) return;
    if (!reply.terminal_bridges || reply.terminal_bridges.review !== review)
      throw new Error('No matching bridge proposal returned');
    this.row = reply.terminal_bridges;
    this.token = this.row.token;
    const change = this.row.change;
    this.note.textContent = change
      ? `Before: ${change.before ? this.names(change.before.terminals) : 'Not installed'} → After: ${change.after ? this.names(change.after.terminals) : 'Removed'}`
      : 'Checking changes…';
  }
  private async commit() {
    await this.automatic.drain();
    if (!this.row || !this.token || this.composing) return;
    const review = this.row.review;
    const token = this.token;
    this.token = null;
    const reply = await send({
      type: 'terminal_bridges',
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
      type: 'terminal_bridges',
      request: { operation: 'cancel', review, input: inputId() },
    });
    if (this.row?.review !== review) return;
    this.clear();
    await this.owner.apply(reply);
  }
  private controls() {
    this.dialog.setAttribute('aria-busy', String(this.automatic.busy));
    const readonly = !!this.selected()?.pinned;
    this.bridge.disabled = this.pending;
    this.scope.disabled = this.pending || readonly;
    for (const input of this.inputs.values())
      input.disabled = this.pending || readonly || input.dataset.allowed !== 'true';
    this.removeButton.disabled = this.pending || this.composing || readonly || !this.selected();
    this.applyButton.disabled =
      this.pending || this.composing || (!this.token && !this.automatic.busy) || readonly;
    this.cancelButton.disabled = this.pending || this.composing;
  }
  private async work(operation: () => Promise<void>) {
    if (this.pending || this.composing) return;
    this.pending = true;
    this.controls();
    try {
      this.error.textContent = '';
      await operation();
    } catch (e) {
      this.error.textContent = errorText(e);
      this.owner.status(errorText(e), true);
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
