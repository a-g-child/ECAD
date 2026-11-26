import { CoreCrossSection, coreSlots } from '../../shared/controls/core-cross-section';
import { AutomaticPreview } from '../../shared/tools/automatic-preview';
/** Captured cable membership editor; the core owns validation, transfers and one-step history. */
import { CableStructureControls } from './cable-structure-controls';
import type { CableBodyRow, CableReviewRow, Reply } from '../../bridge/types';
import { element } from '../../shared/controls/ui';
import { dialogFrame } from '../../shared/controls/dialog-frame';
import { textEditor } from '../../text';
import { send, inputId, errorText } from '../../bridge/transport';
export class CableTool {
  private dialog = element('dialog', 'settings-dialog');
  private target = element('select', 'property-input');
  private newSpares = element('input', 'property-input');
  private designation = textEditor('property-input property-text', 2);
  private endpoints = [element('select', 'property-input'), element('select', 'property-input')];
  private remove = element('input');
  private removeLabel = element('label', 'settings-field');
  private coreFields = element('div', 'settings-form');
  private changes = element('div', 'settings-form');
  private note = element('p', 'settings-note');
  private error = element('p', 'settings-error');
  private applyButton = element('button', 'plain', 'Apply cable changes');
  private cancelButton = element('button', 'plain', 'Cancel');
  private fields: {
    id: string;
    member: HTMLInputElement;
    transfer: HTMLInputElement;
    owner: string | null;
  }[] = [];
  private row: CableReviewRow | null = null;
  private token: string | null = null;
  private pending = false;
  private preset: Reply['cable_preset'];
  private layout = new CoreCrossSection(() => this.edited());
  private structure = new CableStructureControls(() => this.edited(true));
  private composing = false;
  private mode: 'grouping' | 'structure' | null = null;
  private dirty = false;
  get active() {
    return this.row !== null;
  }
  private automatic = new AutomaticPreview(
    (current) => this.preview(this.mode === 'structure', current),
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
    this.dialog.setAttribute('aria-label', 'Cables and cores');
    this.target.setAttribute('aria-label', 'Cable');
    this.designation.setAttribute('aria-label', 'Cable designation');
    this.newSpares.setAttribute('aria-label', 'New spare cores');
    this.newSpares.inputMode = 'numeric';
    this.newSpares.addEventListener('input', () => {
      this.updateCoreSlots();
      this.edited();
    });
    this.remove.type = 'checkbox';
    this.remove.setAttribute('aria-label', 'Remove cable grouping');
    this.removeLabel.append(
      this.remove,
      element('span', '', 'Remove this cable grouping · retain its conductors'),
    );
    const form = element('div', 'settings-form');
    form.append(this.target, this.label('Designation', this.designation));
    this.endpoints.forEach((input, index) => {
      input.setAttribute('aria-label', `Cable end ${index === 0 ? 'A' : 'B'}`);
      input.addEventListener('change', () => this.edited());
      form.append(this.label(`Overview end ${index === 0 ? 'A' : 'B'}`, input));
    });
    form.append(
      this.label('New spare cores (0–128)', this.newSpares),
      element(
        'p',
        'settings-note',
        'New spares are real conductors with both ends free. Their proposed identities appear before Apply.',
      ),
    );
    this.target.addEventListener('change', () => this.populate());
    this.designation.addEventListener('input', () => this.edited());
    this.remove.addEventListener('change', () => this.edited());
    this.applyButton.addEventListener('click', () => void this.work(() => this.commit()));
    this.cancelButton.addEventListener('click', () => void this.work(() => this.cancel()));
    this.dialog.addEventListener('cancel', (e) => {
      e.preventDefault();
      if (!this.pending && !this.composing) void this.work(() => this.cancel());
    });
    this.dialog.addEventListener('compositionstart', () => {
      this.composing = true;
      this.token = null;
      this.automatic.reset();
      this.controls();
    });
    this.dialog.addEventListener('compositionend', () => {
      this.composing = false;
      this.edited(this.mode === 'structure');
    });
    const actions = element('div', 'settings-actions');
    actions.append(this.applyButton, this.cancelButton);
    this.error.setAttribute('role', 'alert');
    this.dialog.append(
      element('h2', '', 'Cables and cores'),
      element(
        'p',
        'settings-note',
        'A/B overview endpoints must match each attached core end. Transfers require explicit approval. Existing wiring and routes stay as they are; new spare cores have no terminal attachments or routes.',
      ),
      form,
      this.layout.root,
      this.removeLabel,
      this.coreFields,
      this.structure.root,
      this.note,
      this.changes,
      this.error,
      actions,
    );
    dialogFrame(this.dialog, 'cable', this.applyButton, this.cancelButton);
    document.body.append(this.dialog);
  }
  private label(text: string, input: HTMLElement) {
    const label = element('label', 'settings-field');
    label.append(element('span', '', text), input);
    return label;
  }
  begin(row: CableReviewRow, preset?: Reply['cable_preset']) {
    this.automatic.reset();
    this.row = row;
    this.preset = preset;
    this.composing = false;
    this.target.replaceChildren();
    const create = element('option', '', 'New cable');
    create.value = row.new_id;
    this.target.append(create);
    for (const cable of row.cables) {
      const option = element('option', '', `${cable.designation} · ${cable.id}`);
      option.value = cable.id;
      this.target.append(option);
    }
    this.target.value = row.selected_id ?? row.new_id;
    this.populate();
    if (preset) {
      this.designation.value = preset.name;
      this.newSpares.value = preset.cores;
      this.updateCoreSlots();
      this.edited();
    }
    this.dialog.showModal();
    this.owner.controls();
  }
  private cableLabel(id: string) {
    return this.row!.cables.find((c) => c.id === id)?.designation ?? id;
  }
  private populate() {
    if (!this.row) return;
    const body = this.row.cables.find((c) => c.id === this.target.value);
    this.layout.bind(body?.conductors ?? [], {
      ...Object.fromEntries(this.row.conductors.map((c) => [c.id, c.physical])),
      ...Object.fromEntries(
        (!body && this.preset ? coreSlots(this.preset.cores) : []).map((slot) => {
          const p = this.preset!.core_layout[slot];
          return [
            'spare:' + slot,
            {
              mark: p?.mark ?? '',
              colours: p?.colours ?? [],
              area_mm2: p?.area_mm2 || this.preset!.area_mm2,
            },
          ];
        }),
      ),
    });
    this.layout.root.hidden = !body?.conductors.length;
    this.layout.root.open = !!body;
    this.structure.bind(this.row, body);
    this.mode = null;
    this.dirty = false;
    this.token = null;
    this.error.textContent = '';
    this.changes.replaceChildren();
    this.designation.value = body?.designation ?? '';
    this.newSpares.value = '0';
    this.remove.checked = false;
    this.removeLabel.hidden = !body;
    this.endpoints.forEach((input, index) => {
      input.replaceChildren();
      const blank = element('option', '', 'Choose device or subsystem');
      blank.value = '';
      input.append(blank);
      for (const endpoint of this.row!.endpoints) {
        const option = element('option', '', endpoint.label);
        option.value = endpoint.id;
        input.append(option);
      }
      input.value = body?.endpoints[index] ?? '';
    });
    this.coreFields.replaceChildren(element('h3', '', 'Existing conductors'));
    this.fields = [];
    for (const core of this.row.conductors) {
      const member = element('input');
      member.type = 'checkbox';
      member.checked = body?.conductors.includes(core.id) ?? false;
      member.setAttribute('aria-label', `Include core ${core.id}`);
      const transfer = element('input');
      transfer.type = 'checkbox';
      transfer.setAttribute('aria-label', `Approve transfer ${core.id}`);
      const card = element('fieldset');
      card.append(
        this.label(core.label, member),
        element(
          'p',
          'settings-note',
          `${core.routes} drawing route(s) · ${core.cable ? `Current cable: ${this.cableLabel(core.cable)}` : 'Standalone conductor'}`,
        ),
      );
      if (core.cable && core.cable !== this.target.value)
        card.append(this.label(`Approve transfer from ${this.cableLabel(core.cable)}`, transfer));
      member.addEventListener('change', () => {
        this.updateCoreSlots();
        if (!member.checked) transfer.checked = false;
        this.edited();
      });
      transfer.addEventListener('change', () => this.edited());
      this.fields.push({ id: core.id, member, transfer, owner: core.cable });
      this.coreFields.append(card);
    }
    if (!this.row.conductors.length)
      this.coreFields.append(
        element(
          'p',
          'settings-note',
          'No conductors yet. You can create an empty cable between existing overview endpoints.',
        ),
      );
    this.updateCoreSlots();
    this.note.textContent =
      'Changes are checked automatically. Apply or cancel grouping edits before editing construction or switching cables. Source-owned cable structure requires Make local or revision adoption.';
    this.automatic.refresh();
    this.controls();
  }
  private updateCoreSlots() {
    const keys = [
      ...this.fields.filter((f) => f.member.checked).map((f) => f.id),
      ...coreSlots(this.newSpares.value).map((slot) => 'spare:' + slot),
    ];
    this.layout.setKeys(keys);
    this.layout.root.hidden = !keys.length;
  }
  private edited(structure = false) {
    this.mode = structure ? 'structure' : 'grouping';
    this.dirty = true;
    this.token = null;
    this.error.textContent = '';
    this.changes.replaceChildren();
    this.note.textContent = 'Checking the updated cable…';
    if (this.row && !this.composing) this.automatic.refresh();
    this.controls();
  }
  private controls() {
    this.dialog.setAttribute('aria-busy', String(this.automatic.busy));
    const readonly = this.row?.pinned.includes(this.target.value) ?? false;
    const groupingBlocked = this.pending || readonly || this.mode === 'structure';
    this.target.disabled = this.pending || this.dirty;
    this.designation.disabled = groupingBlocked || this.remove.checked;
    this.newSpares.disabled = groupingBlocked || this.remove.checked;
    for (const input of this.endpoints) input.disabled = groupingBlocked || this.remove.checked;
    this.remove.disabled = groupingBlocked;
    for (const field of this.fields) {
      field.member.disabled = groupingBlocked || this.remove.checked;
      field.transfer.disabled =
        groupingBlocked ||
        this.remove.checked ||
        !field.member.checked ||
        !field.owner ||
        field.owner === this.target.value;
    }
    this.layout.controls(groupingBlocked || this.remove.checked);
    this.structure.controls(this.pending || this.composing || readonly || this.mode === 'grouping');
    this.applyButton.disabled =
      this.pending || this.composing || (!this.token && !this.automatic.busy) || readonly;
    this.cancelButton.disabled = this.pending || this.composing;
  }
  private describe(body: CableBodyRow | null) {
    if (!body) return 'No grouping';
    const end = (id: string) => this.row!.endpoints.find((e) => e.id === id)?.label ?? id;
    return `${body.structure.pairs.length} pair(s), ${body.structure.shields.length} screen(s), ${body.structure.bonds.length} bond(s) · ${body.structure.pairs
      .map((p) => `Pair ${p.id}: ${p.cores.join(', ')}`)
      .concat(
        body.structure.shields.map((s) => `Screen ${s.id} covers ${s.cores.join(', ')}`),
        body.structure.bonds.map(
          (b) =>
            `Bond ${b.id}: screen ${b.shield} end ${b.end.toUpperCase()} to terminal ${b.terminal}`,
        ),
      )
      .join(
        '; ',
      )} · ${body.designation} · A: ${end(body.endpoints[0])} → B: ${end(body.endpoints[1])} · Cores (${body.conductors.length}): ${body.conductors.join(', ') || 'empty'}`;
  }
  private async preview(structure: boolean, current: () => boolean) {
    if (!this.row) return;
    if (!current()) return;
    this.token = null;
    const edit = structure
      ? { kind: 'structure', id: this.target.value, structure: this.structure.value() }
      : this.remove.checked
        ? { kind: 'remove', id: this.target.value }
        : {
            kind: 'upsert',
            new_spares: this.newSpares.value,
            id: this.target.value,
            designation: this.designation.value,
            endpoints: this.endpoints.map((e) => e.value),
            conductors: this.fields.filter((f) => f.member.checked).map((f) => f.id),
            physical: this.layout.value(),
            transfers: this.fields
              .filter(
                (f) =>
                  f.member.checked &&
                  f.transfer.checked &&
                  f.owner &&
                  f.owner !== this.target.value,
              )
              .map((f) => f.id),
          };
    const reply = await send({
      type: 'cables',
      request: { operation: 'preview', review: this.row.review, edit },
    });
    if (!current()) return;
    if (!reply.cables || reply.cables.review !== this.row?.review) return;
    if (!reply.cables?.token) throw new Error('Missing complete cable proposal');
    this.token = reply.cables.token;
    this.changes.replaceChildren();
    if (reply.cables.new_spares.length) {
      this.changes.append(element('h3', '', `New spare cores (${reply.cables.new_spares.length})`));
      for (const id of reply.cables.new_spares)
        this.changes.append(element('p', 'settings-note', `New unterminated conductor ${id}`));
    }
    for (const change of reply.cables.changes) {
      const box = element('fieldset');
      box.append(
        element('legend', 'settings-note', `Cable ${change.id}`),
        element('p', 'settings-note', `Before: ${this.describe(change.before)}`),
        element('p', 'settings-note', `After: ${this.describe(change.after)}`),
      );
      this.changes.append(box);
    }
    this.note.textContent = reply.cables.changes.length
      ? `${reply.cables.changes.length} cable grouping(s) change in one undo operation. Existing conductors and all drawing geometry are retained. ${reply.cables.new_spares.length} new conductor(s) are created with both ends free.`
      : 'No changes · history and redo are preserved.';
  }
  private async commit() {
    await this.automatic.drain();
    if (!this.token) return;
    const reply = await send({
      type: 'cables',
      request: { operation: 'commit', token: this.token, input: inputId() },
    });
    this.clear();
    await this.owner.apply(reply);
    this.owner.status(reply.message ?? 'Cable grouping updated');
  }
  private async cancel() {
    this.automatic.reset();
    await this.automatic.drain();
    if (!this.row) return;
    await send({
      type: 'cables',
      request: { operation: 'cancel', review: this.row.review, input: inputId() },
    });
    this.clear();
    this.owner.controls();
    this.owner.status('Cable review cancelled');
  }
  private async work(operation: () => Promise<void>) {
    if (this.pending || this.composing) return;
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
    if (!this.active || event.isComposing || this.composing) return false;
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
