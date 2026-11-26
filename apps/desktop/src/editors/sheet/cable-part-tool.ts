import { AutomaticPreview } from '../../shared/tools/automatic-preview';
/** One captured manufacturer review, retaining unfinished values and committing only closed proposals. */
import { element } from '../../shared/controls/ui';
import { dialogFrame } from '../../shared/controls/dialog-frame';
import { field, options } from '../../shared/controls/form-fields';
import { PreviewQueue } from '../../shared/tools/preview-queue';
import { send, inputId, errorText } from '../../bridge/transport';
import type { Reply } from '../../bridge/types';
import type {
  CablePartReview,
  CablePartEdit,
  CablePartState,
  CableSource,
} from '../../bridge/cable-part-types';
import { CablePartSource } from './cable-part-source';
import { CablePartRequirements } from './cable-part-requirements';
export class CablePartTool {
  private dialog = element('dialog', 'settings-dialog');
  private cable = element('select', 'property-input');
  private part = element('select', 'property-input');
  private source = new CablePartSource(
    () => this.edited(),
    () => this.renderMapping(),
  );
  private requirements = new CablePartRequirements(() => this.edited());
  private mapping = element('fieldset', 'settings-form');
  private acknowledgement = element('input');
  private summary = element('div', 'settings-form');
  private inventory = element('details', 'settings-form');
  private note = element('p', 'settings-note');
  private error = element('p', 'settings-error');
  private applyButton = element('button', 'plain', 'Apply part mapping');
  private cancelButton = element('button', 'plain', 'Cancel');
  private clearButton = element('button', 'plain', 'Clear part selection and requirements');
  private row: CablePartReview | null = null;
  private token: string | null = null;
  private pending = false;
  private composing = false;
  private dirty = false;
  private mappings = new Map<string, HTMLSelectElement>();
  private drafts = new PreviewQueue<{ review: string; edit: CablePartEdit }, Reply>(
    ({ review, edit }) =>
      send({
        type: 'cable_parts',
        request: { operation: 'draft', review, edit },
      }),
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
    this.dialog.setAttribute('aria-label', 'Cable part mapping');
    this.error.setAttribute('role', 'alert');
    const form = element('div', 'settings-form');
    field(form, 'Real cable', this.cable);
    field(form, 'Cable part selection', this.part);
    this.cable.onchange = () => {
      this.chooseCable();
      this.edited(false);
    };
    this.part.onchange = () => {
      this.choosePart();
      this.edited(false);
    };
    this.acknowledgement.type = 'checkbox';
    field(form, 'Accept unverified declarations', this.acknowledgement);
    this.acknowledgement.onchange = () => this.edited();
    this.applyButton.onclick = () => void this.work(() => this.commit());
    this.cancelButton.onclick = () => void this.work(() => this.cancel());
    this.clearButton.onclick = () => {
      const target = this.selected();
      if (!target) return;
      this.requirements.bind(target, { requirements: [], assignment: null });
      this.part.value = '';
      this.choosePart(undefined, { requirements: [], assignment: null });
      this.edited();
    };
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
    actions.append(this.applyButton, this.clearButton, this.cancelButton);
    this.dialog.append(
      element('h2', '', 'Cable part mapping'),
      element(
        'p',
        'settings-note',
        'Declare cable source values and real-core requirements independently. Map every physical part core explicitly to a real cable conductor, including actual spare cores. Unknown declarations remain unverified; checked declarations cover only the modeled requirements.',
      ),
      form,
      this.note,
      this.requirements.root,
      this.source.root,
      this.mapping,
      this.inventory,
      this.summary,
      this.error,
      actions,
    );
    dialogFrame(this.dialog, 'cablePart', this.applyButton, this.cancelButton);
    this.dialog.classList.add('review-dialog-wide');
    document.body.append(this.dialog);
  }
  get active() {
    return this.row !== null;
  }
  begin(row: CablePartReview) {
    this.automatic.reset();
    this.drafts.reset();
    this.row = row;
    this.token = null;
    this.pending = false;
    this.composing = false;
    this.dirty = false;
    this.error.textContent = '';
    this.summary.replaceChildren();
    options(
      this.cable,
      row.cables.map((d) => ({ id: d.id, label: d.label })),
      row.selected_cable ?? row.cables[0]?.id ?? '',
    );
    options(this.part, [
      { id: '', label: 'Unassigned' },
      { id: row.new_part, label: 'New local part declaration' },
      ...row.parts.map((p, i) => ({
        id: p.key,
        label: `${p.manufacturer} · ${p.order_code} · saved revision ${i + 1}`,
      })),
    ]);
    this.chooseCable();
    try {
      if (row.draft) {
        const draft = row.draft;
        const device = row.cables.find((d) => d.id === draft.cable);
        if (device) {
          this.cable.value = device.id;
          this.requirements.bind(device, draft.state);
          this.part.value = draft.state.assignment?.part ?? '';
          this.choosePart(draft.source ?? undefined, draft.state);
          this.dirty = true;
        } else
          this.error.textContent = 'Retained cable is unavailable. Cancel to release this review.';
      }
    } catch (e) {
      this.error.textContent = `Retained draft could not be displayed: ${errorText(e)}. Cancel to release this review.`;
    }
    this.inventory.replaceChildren(element('summary', '', 'Current cable BOM'));
    for (const d of row.cables) {
      const selected = row.parts.find((p) => p.key === d.state.assignment?.part);
      this.inventory.append(
        element(
          'p',
          'settings-note',
          `${d.label}: ${selected ? `${selected.manufacturer} ${selected.order_code}` : 'Unassigned'} · ${d.status}`,
        ),
      );
    }
    if (!this.error.textContent) this.automatic.refresh();
    this.dialog.showModal();
    this.controls();
    this.owner.controls();
  }
  private selected() {
    return this.row?.cables.find((d) => d.id === this.cable.value);
  }
  private chooseCable() {
    const d = this.selected();
    this.mappings.clear();
    if (!d) {
      this.note.textContent = 'Create a real cable before assigning a manufacturer part.';
      this.requirements.root.hidden = true;
      this.source.root.hidden = true;
      this.mapping.hidden = true;
      return;
    }
    this.requirements.root.hidden = false;
    this.requirements.bind(d, d.state);
    this.part.value = d.state.assignment?.part ?? '';
    this.note.textContent = d.editable
      ? 'Requirements and mappings apply to this exact real cable. Unassigning keeps its requirements.'
      : 'Source-owned cable: use Make local before changing requirements or selecting a part.';
    this.choosePart(undefined, d.state);
  }
  private choosePart(source?: CableSource, state?: CablePartState) {
    const row = this.row!;
    this.mappings.clear();
    const d = this.selected();
    const old = state ?? d?.state;
    this.acknowledgement.checked =
      old?.assignment?.part === this.part.value && old.assignment.allow_unverified;
    this.source.root.hidden = !this.part.value;
    this.mapping.hidden = !this.part.value;
    if (!this.part.value) return;
    const body = source ??
      row.parts.find((p) => p.key === this.part.value) ?? {
        key: row.new_part,
        manufacturer: '',
        order_code: '',
        description: '',
        source: '',
        cores: [],
        construction: null,
      };
    this.source.bind(row, body, this.part.value === row.new_part);
    this.renderMapping(
      old?.assignment?.part === this.part.value ? new Map(old.assignment.cores) : undefined,
    );
  }
  private renderMapping(previous?: Map<string, string>) {
    if (!this.row || !this.part.value) return;
    const values = previous ?? new Map([...this.mappings].map(([id, s]) => [id, s.value]));
    this.mapping.replaceChildren(element('legend', '', 'Explicit physical core mapping'));
    this.mappings.clear();
    for (const [i, c] of this.source.value().cores.entries()) {
      const select = element('select', 'property-input');
      options(
        select,
        [
          { id: '', label: 'Choose explicitly' },
          ...(this.selected()?.cores ?? []).map((c) => ({
            id: c.id,
            label: `${c.label}${c.spare ? ' · free-ended spare' : ''}`,
          })),
        ],
        values.get(c.id) ?? '',
      );
      field(this.mapping, `Map part core ${c.designation || i + 1}`, select);
      select.onchange = () => this.edited();
      this.mappings.set(c.id, select);
    }
  }
  private value(): CablePartEdit {
    const row = this.row!;
    return {
      cable: this.cable.value,
      source: this.part.value === row.new_part ? this.source.value() : null,
      state: {
        requirements: this.requirements.value(),
        assignment: this.part.value
          ? {
              part: this.part.value,
              cores: [...this.mappings].map(([p, s]) => [p, s.value]),
              allow_unverified: this.acknowledgement.checked,
            }
          : null,
      },
    };
  }
  private edited(mark = true) {
    if (mark) this.dirty = true;
    this.token = null;
    this.summary.replaceChildren();
    this.error.textContent = '';
    if (this.row && this.selected() && !this.composing)
      this.drafts.propose({ review: this.row.review, edit: this.value() });
    if (this.row && !this.composing) this.automatic.refresh();
    this.controls();
  }
  private controls() {
    this.dialog.setAttribute('aria-busy', String(this.automatic.busy));
    for (const c of this.dialog.querySelectorAll<
      HTMLInputElement | HTMLSelectElement | HTMLButtonElement
    >('input,select,textarea,button'))
      c.disabled = this.pending || (c instanceof HTMLButtonElement && this.composing);
    this.cable.disabled ||= this.dirty;
    this.part.disabled ||=
      (this.dirty && this.part.value === this.row?.new_part) || !this.selected()?.editable;
    this.applyButton.disabled ||=
      (!this.token && !this.automatic.busy) || !this.selected()?.editable;
    this.clearButton.disabled ||= !this.selected()?.editable;
    this.source.setDisabled(this.pending || this.part.value !== this.row?.new_part, this.composing);
    this.acknowledgement.disabled = this.pending || !this.selected()?.editable;
    this.requirements.root.disabled = this.pending || !this.selected()?.editable;
    this.mapping.disabled = this.pending || !this.selected()?.editable;
  }
  private async preview(current: () => boolean) {
    await this.drafts.drain();
    if (!this.row || !current()) return;
    this.token = null;
    const review = this.row.review;
    const reply = await send({
      type: 'cable_parts',
      request: { operation: 'preview', review, edit: this.value() },
    });
    if (!current()) return;
    if (this.row?.review !== review) return;
    const row = reply.cable_parts;
    if (!row || row.review !== review) throw new Error('No matching part review returned');
    this.row = row;
    this.token = row.token;
    this.summary.replaceChildren();
    if (row.summary) this.summary.append(element('p', 'settings-note', row.summary));
    for (const f of row.findings) {
      const real = this.selected()?.cores.find((c) => c.id === f.conductor)?.label;
      const physical = this.part.value
        ? this.source.value().cores.find((c) => c.id === f.part_core)?.designation
        : undefined;
      this.summary.append(
        element(
          'p',
          f.incompatible ? 'settings-error' : 'settings-note',
          `${f.incompatible ? 'Incompatible' : 'Unverified'}${real ? ` · real core ${real}` : ''}${physical ? ` · part ${physical}` : ''}: ${f.message}`,
        ),
      );
    }
    this.error.textContent = row.error ?? '';
  }
  private async commit() {
    await this.automatic.drain();
    if (!this.token) return;
    const token = this.token;
    this.token = null;
    const reply = await send({
      type: 'cable_parts',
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
      type: 'cable_parts',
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
