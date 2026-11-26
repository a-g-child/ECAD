import { AutomaticPreview } from '../../shared/tools/automatic-preview';
/** One captured numbering review; the core generates and validates every closed old/new map. */
import type { Reply, WireNumberingRow } from '../../bridge/types';
import { element } from '../../shared/controls/ui';
import { dialogFrame } from '../../shared/controls/dialog-frame';
import { send, inputId, errorText } from '../../bridge/transport';
export class WireNumberingTool {
  private dialog = element('dialog', 'settings-dialog');
  private prefix = element('input', 'property-input');
  private suffix = element('input', 'property-input');
  private start = element('input', 'property-input');
  private step = element('input', 'property-input');
  private digits = element('input', 'property-input');
  private replace = element('input');
  private table = element('table');
  private note = element('p', 'settings-note');
  private error = element('p', 'settings-error');
  private applyButton = element('button', 'plain', 'Apply numbers');
  private cancelButton = element('button', 'plain', 'Cancel');
  private row: WireNumberingRow | null = null;
  private token: string | null = null;
  private pending = false;
  private composing = false;
  private automatic = new AutomaticPreview(
    (current) => this.preview(current),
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
    this.dialog.setAttribute('aria-label', 'Number wires');
    this.replace.type = 'checkbox';
    const form = element('div', 'settings-form');
    for (const [label, input] of [
      ['Prefix', this.prefix],
      ['Suffix', this.suffix],
      ['Start', this.start],
      ['Step', this.step],
      ['Minimum digits', this.digits],
      ['Replace existing numbers', this.replace],
    ] as const) {
      input.setAttribute('aria-label', label);
      if ([this.start, this.step, this.digits].includes(input)) input.inputMode = 'numeric';
      const field = element('label', 'settings-field');
      field.append(element('span', '', label), input);
      input.addEventListener('input', () => this.edited());
      form.append(field);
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
    this.dialog.append(
      element('h2', '', 'Number wires'),
      element(
        'p',
        'settings-note',
        'Only the captured real conductors are included, in conductor-ID order. Existing numbers are preserved unless replacement is selected. Collisions reject the whole proposal.',
      ),
      form,
      this.note,
      this.table,
      this.error,
      actions,
    );
    dialogFrame(this.dialog, 'numbering', this.applyButton, this.cancelButton);
    document.body.append(this.dialog);
  }
  get active() {
    return this.row !== null;
  }
  begin(row: WireNumberingRow) {
    this.automatic.reset();
    this.row = row;
    this.prefix.value = 'W';
    this.suffix.value = '';
    this.start.value = '1';
    this.step.value = '1';
    this.digits.value = '3';
    this.replace.checked = false;
    this.token = null;
    this.error.textContent = '';
    this.composing = false;
    this.render();
    this.automatic.refresh();
    this.dialog.showModal();
    this.controls();
    this.owner.controls();
  }
  private edited() {
    this.token = null;
    this.error.textContent = '';
    if (this.row) {
      this.row = {
        ...this.row,
        token: null,
        changed: '0',
        rows: this.row.rows.map((row) => ({
          ...row,
          after: null,
          changed: false,
          preserved: false,
        })),
      };
      this.render();
    }
    if (this.row && !this.composing) this.automatic.refresh();
    this.controls();
  }
  private render() {
    if (!this.row) return;
    this.note.textContent = this.token
      ? `${this.row.changed} number(s) will change · Apply keeps this exact proposal.`
      : 'Proposed numbers update automatically.';
    this.table.replaceChildren();
    const header = element('tr');
    for (const label of ['Conductor', 'Current number', 'Proposed number', 'Result'])
      header.append(element('th', '', label));
    this.table.append(header);
    for (const row of this.row.rows) {
      const tr = element('tr');
      tr.dataset.numberingConductor = row.conductor;
      for (const value of [
        row.conductor,
        row.before ?? 'Unnumbered',
        row.after ?? 'Checking changes…',
        row.after === null
          ? 'Pending'
          : row.preserved
            ? 'Preserved existing'
            : row.changed
              ? 'Change'
              : 'Already matches',
      ])
        tr.append(element('td', '', value));
      this.table.append(tr);
    }
  }
  private async preview(current: () => boolean) {
    if (!this.row || this.composing) return;
    if (!current()) return;
    this.token = null;
    const review = this.row.review;
    const reply = await send({
      type: 'wire_numbering',
      request: {
        operation: 'preview',
        review,
        options: {
          prefix: this.prefix.value,
          suffix: this.suffix.value,
          start: this.start.value,
          step: this.step.value,
          min_digits: this.digits.value,
          replace_existing: this.replace.checked,
        },
      },
    });
    if (!current()) return;
    if (this.row?.review !== review) return;
    if (!reply.wire_numbering || reply.wire_numbering.review !== review)
      throw new Error('No matching numbering proposal returned');
    this.row = reply.wire_numbering;
    this.token = this.row.token;
    this.render();
  }
  private async commit() {
    await this.automatic.drain();
    if (!this.token || !this.row || this.composing) return;
    const review = this.row.review;
    const token = this.token;
    this.token = null;
    const reply = await send({
      type: 'wire_numbering',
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
      type: 'wire_numbering',
      request: { operation: 'cancel', review: this.row.review, input: inputId() },
    });
    if (this.row?.review !== review) return;
    this.clear();
    await this.owner.apply(reply);
  }
  private controls() {
    this.dialog.setAttribute('aria-busy', String(this.automatic.busy));
    for (const input of [
      this.prefix,
      this.suffix,
      this.start,
      this.step,
      this.digits,
      this.replace,
    ])
      input.disabled = this.pending;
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
