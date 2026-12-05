import { PartPicker, reviewCatalogue } from '../../workspace/manufacturer-part-picker';
/** Captured symbol/MFP choice; preview and draft queues retain the exact closed proposal. */
import { ReferenceMapping } from '../../shared/controls/reference-mapping';
import { AutomaticPreview } from '../../shared/tools/automatic-preview';
import { element } from '../../shared/controls/ui';
import { dialogFrame } from '../../shared/controls/dialog-frame';
import { field, options } from '../../shared/controls/form-fields';
import { PreviewQueue } from '../../shared/tools/preview-queue';
import { send, inputId, errorText } from '../../bridge/transport';
import type { Reply } from '../../bridge/types';
import type { PartReview, PartEdit, ReferencePartEdit } from '../../bridge/manufacturer-part-types';
export class ManufacturerPartTool {
  private dialog = element('dialog', 'settings-dialog');
  private device = element('select', 'property-input');
  private fixed = element('p', 'mapping-fixed-target');
  private picker = new PartPicker();
  private part = this.picker.select;
  private mapping = new ReferenceMapping(() => this.edited());
  private error = element('p', 'settings-error');
  private applyButton = element('button', 'plain', 'Apply part mapping');
  private cancelButton = element('button', 'plain', 'Cancel');
  private row: PartReview | null = null;
  private token: string | null = null;
  private pending = false;
  private composing = false;
  private retainedError = false;
  private drafts = new PreviewQueue<{ review: string; edit: PartEdit }, Reply>(
    ({ review, edit }) =>
      send({ type: 'manufacturer_parts', request: { operation: 'draft', review, edit } }),
    () => {},
    (e) => {
      this.token = null;
      this.error.textContent = errorText(e);
    },
    () => this.controls(),
  );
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
      apply: (r: Reply) => Promise<void>;
      controls: () => void;
      status: (m: string, e?: boolean) => void;
    },
  ) {
    this.dialog.setAttribute('aria-label', 'Manufacturer part mapping');
    this.error.setAttribute('role', 'alert');
    const form = element('div', 'part-mapping-sources');
    const target = element('div');
    target.append(this.device, this.fixed);
    field(form, 'Symbol', target);
    field(form, 'Manufacturer part', this.picker.root);
    this.picker.root.removeAttribute('aria-label');
    this.device.setAttribute('aria-label', 'Target symbol');
    this.part.setAttribute('aria-label', 'Manufacturer part');
    this.device.onchange = () => {
      this.chooseDevice();
      this.edited();
    };
    this.part.onchange = () => {
      this.choosePart();
      this.edited();
    };
    this.applyButton.onclick = () => void this.work(() => this.commit());
    this.cancelButton.onclick = () => void this.work(() => this.cancel());
    this.dialog.addEventListener('compositionstart', () => {
      this.composing = true;
      this.token = null;
      this.automatic.reset();
      this.drafts.reset();
      this.controls();
    });
    this.dialog.addEventListener('compositionend', () => {
      this.composing = false;
      this.edited();
    });
    this.dialog.addEventListener('cancel', (e) => {
      e.preventDefault();
      if (!this.pending && !this.composing) void this.work(() => this.cancel());
    });
    const actions = element('div', 'settings-actions');
    actions.append(this.cancelButton, this.applyButton);
    this.dialog.append(
      element('h2', '', 'Manufacturer part mapping'),
      form,
      this.mapping.root,
      this.error,
      actions,
    );
    dialogFrame(this.dialog, 'devicePart', this.applyButton, this.cancelButton);
    this.dialog.classList.add('part-mapping-dialog', 'device-part-mapping-dialog');
    document.body.append(this.dialog);
  }
  get active() {
    return this.row !== null;
  }
  begin(row: PartReview) {
    this.automatic.reset();
    this.drafts.reset();
    this.row = row;
    this.token = null;
    this.pending = this.composing = this.retainedError = false;
    this.error.textContent = '';
    options(
      this.device,
      row.devices.filter((d) => d.symbol).map((d) => ({ id: d.id, label: d.label })),
      row.selected_device ?? row.devices.find((d) => d.symbol)?.id ?? '',
    );
    this.picker.bind(
      [
        { id: '', label: 'Unassigned' },
        ...row.parts.map((p) => ({ id: p.key, label: `${p.manufacturer} · ${p.order_code}` })),
      ],
      '',
      reviewCatalogue(row),
    );
    this.device.hidden = !!row.selected_device;
    this.fixed.hidden = !row.selected_device;
    this.chooseDevice();
    if (row.draft) {
      if ('kind' in row.draft && row.draft.kind === 'reference_mapping') {
        const draft = row.draft;
        const d = row.devices.find(
          (d) => d.id === draft.device && d.symbol?.body.key === draft.symbol,
        );
        if (
          d &&
          (!row.selected_device || d.id === row.selected_device) &&
          (!draft.part || row.parts.some((p) => p.key === draft.part))
        ) {
          this.device.value = d.id;
          this.part.value = draft.part;
          this.choosePart(draft);
        } else this.retainedError = true;
      } else this.retainedError = true;
      if (this.retainedError)
        this.error.textContent =
          'This retained draft uses an older or unavailable target. Cancel to release it before starting a new assignment.';
    }
    if (!this.retainedError) this.automatic.refresh();
    this.dialog.showModal();
    this.controls();
    this.owner.controls();
  }
  private selected() {
    return this.row?.devices.find((d) => d.id === this.device.value);
  }
  private chooseDevice() {
    const d = this.selected();
    this.fixed.textContent = d
      ? `${d.label} · ${d.symbol?.body.name ?? ''}`
      : 'No placed symbol available';
    this.part.value = d?.state.assignment?.part ?? '';
    this.choosePart();
  }
  private choosePart(draft?: ReferencePartEdit) {
    const d = this.selected();
    let saved:
      Partial<import('../../shared/controls/reference-mapping').ReferenceMappingValue> | undefined =
      draft ?? (d?.mapping?.part === this.part.value ? d.mapping : undefined);
    if (!saved && d?.state.assignment?.part === this.part.value) {
      const physical = new Map(d.state.assignment.terminals);
      const links = (d.symbol?.terminals ?? []).flatMap(([pin, terminal]) => {
        const contact = [...physical].find(([, target]) => target === terminal)?.[0];
        return contact ? [{ pin, connection: `terminal:${contact}` }] : [];
      });
      saved = { mode: 'custom', links };
    }
    saved ??= this.row?.mappings?.find(
      (m) => m.symbol === d?.symbol?.body.key && m.part === this.part.value,
    );
    this.mapping.root.hidden = !!d?.symbol?.selection_only || !this.part.value;
    this.mapping.bind(
      d?.symbol?.body ?? null,
      (this.row?.connections[this.part.value] ?? []).map((e) => ({ id: e.id, label: e.reference })),
      saved,
    );
  }
  private value(): ReferencePartEdit {
    return {
      kind: 'reference_mapping',
      device: this.device.value,
      symbol: this.selected()?.symbol?.body.key ?? '',
      part: this.part.value,
      ...(this.selected()?.symbol?.selection_only
        ? { mode: 'selection' as const, links: [] }
        : this.mapping.value()),
    };
  }
  private edited() {
    this.token = null;
    if (this.retainedError) return;
    this.error.textContent = '';
    if (this.row && this.selected() && !this.composing)
      this.drafts.propose({ review: this.row.review, edit: this.value() });
    if (this.row && !this.composing) this.automatic.refresh();
    this.controls();
  }
  private controls() {
    this.dialog.setAttribute('aria-busy', String(this.automatic.busy));
    const disabled = this.pending || this.retainedError || !this.selected()?.editable;
    this.device.disabled = this.pending || this.retainedError;
    this.picker.controls(disabled);
    this.mapping.controls(disabled || this.composing);
    this.applyButton.disabled =
      disabled ||
      this.composing ||
      (!this.token && !this.automatic.busy) ||
      (!!this.part.value && !this.selected()?.symbol?.selection_only && !this.mapping.complete);
    this.cancelButton.disabled = this.pending || this.composing;
  }
  private async preview(current: () => boolean) {
    await this.drafts.drain();
    if (!this.row || !current() || this.retainedError) return;
    this.token = null;
    const review = this.row.review;
    const reply = await send({
      type: 'manufacturer_parts',
      request: { operation: 'preview', review, edit: this.value() },
    });
    if (!current() || this.row?.review !== review) return;
    const row = reply.manufacturer_parts;
    if (!row || row.review !== review) throw new Error('No matching part review returned');
    this.row = row;
    this.token = row.token;
    this.error.textContent = row.error ?? '';
  }
  private async commit() {
    await this.automatic.drain();
    if (!this.token) return;
    const token = this.token;
    this.token = null;
    const reply = await send({
      type: 'manufacturer_parts',
      request: { operation: 'commit', token, input: inputId() },
    });
    this.clear();
    await this.owner.apply(reply);
  }
  private async cancel() {
    this.automatic.reset();
    await this.automatic.drain();
    await this.drafts.drain();
    if (!this.row) return;
    const reply = await send({
      type: 'manufacturer_parts',
      request: { operation: 'cancel', review: this.row.review, input: inputId() },
    });
    this.clear();
    await this.owner.apply(reply);
  }
  private async work(run: () => Promise<void>) {
    if (this.pending || this.composing) return;
    this.pending = true;
    this.controls();
    try {
      await run();
    } catch (e) {
      this.token = null;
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
    this.drafts.reset();
    this.row = null;
    this.token = null;
    if (this.dialog.open) this.dialog.close();
    this.owner.controls();
  }
  key(e: KeyboardEvent) {
    if (!this.active || this.pending || this.composing || e.isComposing || e.repeat) return false;
    if (e.key === 'Escape') {
      e.preventDefault();
      void this.work(() => this.cancel());
      return true;
    }
    if (e.key === 'Enter' && (e.ctrlKey || e.metaKey)) {
      e.preventDefault();
      void this.work(() => this.commit());
      return true;
    }
    return false;
  }
}
