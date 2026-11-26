import type { PlacementContinuation } from '../../shared/tools/placement-continuation';
import { dialogFrame } from '../../shared/controls/dialog-frame';
/** Reviewed exact or pointer placement retains complete body/pin/terminal identity intent. */
import type { PlacementStart } from '../../shared/tools/placement-tool';
import type { Context, Reply, Snapshot } from '../../bridge/types';
import { send, inputId, errorText } from '../../bridge/transport';
import { element } from '../../shared/controls/ui';
import { dimension, readDimension, writeDimension } from '../../shared/controls/dimensions';
import { SymbolBindings } from './symbol-bindings';
import { SymbolBodyPreview } from './symbol-body-preview';
export class SymbolPlacement {
  private dialog = element('dialog', 'settings-dialog symbol-placement-dialog');
  private form = element('form', 'settings-form');
  private body = element('div', 'metadata-fields');
  private title = element('h2');
  private error = element('div', 'settings-error');
  private place = element('button', 'plain', 'Place device');
  private cancel = element('button', 'plain', 'Cancel');
  private another = element('button', 'plain', 'Place another');
  private pointer = element('button', 'plain', 'Place with pointer');
  private captured: Context | null = null;
  private snapshot: Snapshot | null = null;
  private existing = false;
  private targetDevice: string | undefined;
  private device = element('select', 'property-input');
  private symbol = element('select', 'property-input');
  private designation = element('input', 'property-input');
  private x = element('input', 'property-input');
  private y = element('input', 'property-input');
  private pending = false;
  private composing = false;
  private failure = '';
  private lastSource: string | null = null;
  private preview = new SymbolBodyPreview();
  private bindings = new SymbolBindings(() => this.controls());
  get active() {
    return this.dialog.open;
  }
  constructor(
    host: HTMLElement,
    private apply: (reply: Reply) => Promise<void>,
    private beginPointer: (context: Context, values: PlacementStart) => Promise<void>,
    private continuation: PlacementContinuation,
  ) {
    this.title.id = 'symbol-placement-heading';
    this.dialog.setAttribute('aria-labelledby', this.title.id);
    this.error.setAttribute('role', 'alert');
    this.cancel.type = this.place.type = this.another.type = 'button';
    this.pointer.type = 'submit';
    const actions = element('div', 'settings-actions');
    actions.append(this.cancel, this.place, this.another, this.pointer);
    this.form.append(this.title, this.body, this.error, actions);
    this.dialog.append(this.form);
    dialogFrame(this.dialog, 'symbols', this.pointer, this.cancel, this.form);
    host.append(this.dialog);
    this.form.addEventListener('input', () => {
      this.failure = '';
      this.controls();
    });
    this.form.addEventListener('compositionstart', () => {
      this.composing = true;
      this.controls();
    });
    this.form.addEventListener('compositionend', () => {
      this.composing = false;
      this.controls();
    });
    this.another.addEventListener('keydown', (e) => {
      if ((e.repeat || e.isComposing) && ['Enter', ' '].includes(e.key)) e.preventDefault();
    });
    this.cancel.addEventListener('click', () => this.dialog.close());
    this.place.addEventListener('click', () => void this.commit());
    this.another.title =
      'Place at the exact position and prepare another with fresh placement identities.';
    this.another.addEventListener('click', () => void this.commit(true));
    this.dialog.addEventListener('cancel', (event) => {
      if (this.pending || this.composing) event.preventDefault();
    });
    this.form.addEventListener('submit', (event) => {
      event.preventDefault();
      void this.startPointer();
    });
    this.symbol.addEventListener('change', () => this.sourceChanged());
    this.device.addEventListener('change', () => this.renderBindings());
    this.x.value = this.y.value = '0';
    dimension(this.x);
    dimension(this.y);
  }
  open(context: Context, snapshot: Snapshot, existing: boolean, preferred?: string) {
    if (this.active) return;
    this.captured = structuredClone({ ...context, focus: 'canvas' });
    this.snapshot = snapshot;
    this.composing = false;
    this.existing = existing;
    this.title.textContent = existing ? 'Place existing device representation' : 'Place symbol';
    this.place.textContent = existing ? 'Place representation' : 'Place device';
    this.body.replaceChildren();
    this.device.replaceChildren();
    this.symbol.replaceChildren();
    this.failure = '';
    this.error.textContent = '';
    for (const body of snapshot.symbol_bodies) {
      const option = element('option', '', body.name);
      option.value = body.key;
      this.symbol.append(option);
    }
    const selectedSymbol = context.selection.find((t) => t.kind === 'symbol');
    const representation = selectedSymbol
      ? snapshot.scene.find((r) => r.target.kind === 'symbol' && r.target.id === selectedSymbol.id)
          ?.symbol
      : undefined;
    this.targetDevice =
      context.selection.find((t) => t.kind === 'device')?.id ?? representation?.device;
    const terminalCount = snapshot.objects.filter(
      (r) =>
        r.target.kind === 'terminal' &&
        r.parent?.kind === 'device' &&
        r.parent.id === this.targetDevice,
    ).length;
    this.symbol.value =
      preferred ??
      representation?.source ??
      (this.targetDevice
        ? snapshot.symbol_bodies.find((b) => b.pins.length === terminalCount)?.key
        : undefined) ??
      snapshot.symbol_bodies.find((b) => b.key === this.lastSource)?.key ??
      snapshot.symbol_bodies.find((b) => !b.preset)?.key ??
      snapshot.symbol_bodies.find((b) => b.preset)?.key ??
      snapshot.symbol_bodies[0]?.key ??
      '';
    const devices = snapshot.objects.filter((r) => r.target.kind === 'device');
    let number = 1;
    while (devices.some((r) => r.label === `-X${number}`)) number++;
    this.designation.value = `-X${number}`;
    writeDimension(this.x, '0');
    writeDimension(this.y, '0');
    this.body.append(
      element(
        'p',
        '',
        existing
          ? 'Choose a symbol and map it to existing equipment. Then place it on the active drawing sheet.'
          : 'Review the device designation and terminal mapping, then place the symbol on the sheet.',
      ),
    );
    for (const [caption, field] of [
      ['Symbol body', this.symbol],
      [existing ? 'Device' : 'Designation', existing ? this.device : this.designation],
      ['Origin X', this.x],
      ['Origin Y', this.y],
    ] as const) {
      const label = element('label', 'settings-field');
      field.setAttribute('aria-label', caption);
      label.append(element('span', '', caption), field);
      this.body.append(label);
      if (field === this.symbol) this.body.append(this.preview.root);
    }
    this.body.append(this.bindings.root);
    this.sourceChanged();
    this.dialog.showModal();
    (existing ? this.device : this.designation).focus();
  }
  private get source() {
    return this.snapshot?.symbol_bodies.find((b) => b.key === this.symbol.value);
  }
  private sourceChanged() {
    this.failure = '';
    if (!this.snapshot) return;
    this.lastSource = this.symbol.value;
    this.preview.render(this.source, this.existing);
    const selected = this.device.value || this.targetDevice;
    this.device.replaceChildren();
    for (const device of this.snapshot.objects.filter((r) => r.target.kind === 'device')) {
      const count = this.snapshot.objects.filter(
        (r) =>
          r.target.kind === 'terminal' &&
          r.parent?.kind === 'device' &&
          r.parent.id === device.target.id,
      ).length;
      if (count !== this.source?.pins.length) continue;
      const option = element('option', '', device.label);
      option.value = device.target.id;
      this.device.append(option);
    }
    if (selected && [...this.device.options].some((o) => o.value === selected))
      this.device.value = selected;
    else if (this.targetDevice) this.device.selectedIndex = -1;
    this.renderBindings();
  }
  private renderBindings() {
    if (this.snapshot)
      this.bindings.render(this.source, this.snapshot, this.existing, this.device.value);
    this.controls();
  }
  private controls() {
    const valid = !!this.source && (!this.existing || !!this.device.value) && this.bindings.valid;
    this.another.disabled =
      this.pointer.disabled =
      this.place.disabled =
        this.pending || this.composing || !valid;
    this.cancel.disabled = this.pending;
    if (!this.pending)
      this.error.textContent =
        this.failure ||
        (valid
          ? ''
          : this.existing && !this.device.value
            ? this.device.options.length
              ? 'Choose a compatible device and review every binding.'
              : 'No device has the terminal count required by this body.'
            : 'Every pin requires a distinct, nonblank terminal binding.');
  }
  private values() {
    return {
      device: this.existing ? this.device.value : null,
      symbol: this.symbol.value,
      mapping: this.bindings.value,
      designation: this.designation.value,
      position: [readDimension(this.x), readDimension(this.y)] as [string, string],
    };
  }
  private async startPointer() {
    if (this.pending || this.composing || !this.captured) return;
    try {
      const values = this.values();
      this.dialog.close();
      await this.beginPointer(this.captured, {
        ...values,
        text: this.existing ? this.device.selectedOptions[0].text : values.designation,
      });
    } catch (error) {
      this.failure = errorText(error);
      this.error.textContent = this.failure;
    }
  }
  private async commit(another = false) {
    if (this.pending || this.composing || !this.captured) return;
    const capture = another ? this.continuation.capture(this.captured) : null;
    this.failure = '';
    this.pending = true;
    this.controls();
    try {
      const values = this.values();
      const reply = await send({
        type: 'place_symbol',
        context: this.captured,
        ...values,
        input: inputId(),
      });
      this.dialog.close();
      await this.apply(reply);
      if (another) {
        const next = this.continuation.resume(capture, reply);
        if (next)
          await this.beginPointer(
            next.context,
            this.continuation.symbol(
              { ...values, text: values.designation },
              values.designation,
              values.position,
              next.snapshot,
            ),
          );
      }
    } catch (error) {
      this.failure = errorText(error);
      this.error.textContent = this.failure;
    } finally {
      this.pending = false;
      this.controls();
    }
  }
}
