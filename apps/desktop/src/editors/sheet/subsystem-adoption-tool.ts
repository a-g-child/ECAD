import { AutomaticPreview } from '../../shared/tools/automatic-preview';
/** Captured offline revision choices, transient queued drafts and explicit closed adoption. */
import { element } from '../../shared/controls/ui';
import { dialogFrame } from '../../shared/controls/dialog-frame';
import { field, options } from '../../shared/controls/form-fields';
import { PreviewQueue } from '../../shared/tools/preview-queue';
import { send, inputId, errorText } from '../../bridge/transport';
import type { Reply } from '../../bridge/types';
import type {
  SubsystemAdoptionEdit,
  SubsystemAdoptionReview,
} from '../../bridge/subsystem-adoption-types';
export class SubsystemAdoptionTool {
  private dialog = element('dialog', 'settings-dialog');
  private root = element('select', 'property-input');
  private target = element('select', 'property-input');
  private current = element('p', 'settings-note');
  private note = element('p', 'settings-note');
  private results = element('div', 'settings-form');
  private error = element('p', 'settings-error');
  private applyButton = element('button', 'plain', 'Apply subsystem update');
  private cancelButton = element('button', 'plain', 'Cancel');
  private row: SubsystemAdoptionReview | null = null;
  private token: string | null = null;
  private pending = false;
  private composing = false;
  private drafts = new PreviewQueue<{ review: string; edit: SubsystemAdoptionEdit }, Reply>(
    ({ review, edit }) =>
      send({
        type: 'subsystem_adoption',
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
      status: (m: string, error?: boolean) => void;
    },
  ) {
    this.dialog.setAttribute('aria-label', 'Subsystem revision review');
    this.error.setAttribute('role', 'alert');
    const form = element('div', 'settings-form');
    field(form, 'Subsystem occurrence', this.root);
    field(form, 'Target bundled revision', this.target);
    this.root.onchange = () => {
      this.choose();
      this.edited();
    };
    this.target.onchange = () => this.edited();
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
    actions.append(this.applyButton, this.cancelButton);
    this.dialog.append(
      element('h2', '', 'Subsystem revision review'),
      element(
        'p',
        'settings-note',
        'Choose one pinned occurrence and an exact bundled revision. Review electrical changes, independent requirements and explicit manufacturer maps before applying. Other occurrences stay pinned. Interface conflicts require resolution outside this review; local variants require a separate merge.',
      ),
      form,
      this.current,
      this.note,
      this.results,
      this.error,
      actions,
    );
    dialogFrame(this.dialog, 'revisions', this.applyButton, this.cancelButton);
    this.dialog.classList.add('review-dialog-wide');
    document.body.append(this.dialog);
  }
  get active() {
    return this.row !== null;
  }
  begin(row: SubsystemAdoptionReview) {
    this.automatic.reset();
    this.drafts.reset();
    this.row = row;
    this.token = null;
    this.pending = false;
    this.composing = false;
    this.results.replaceChildren();
    this.error.textContent = '';
    options(
      this.root,
      row.occurrences.map((r) => ({ id: r.id, label: r.label })),
      row.selected_root ??
        row.occurrences.find((r) => !r.local)?.id ??
        row.occurrences[0]?.id ??
        '',
    );
    this.choose();
    if (row.draft) {
      const draft = row.draft;
      if (
        typeof draft.root === 'string' &&
        typeof draft.target === 'string' &&
        row.occurrences.some((r) => r.id === draft.root)
      ) {
        this.root.value = draft.root;
        this.choose();
        if (![...this.target.options].some((r) => r.value === draft.target))
          options(
            this.target,
            [...this.target.options]
              .map((r) => ({ id: r.value, label: r.text }))
              .concat({
                id: draft.target,
                label: `Unavailable retained revision · ${draft.target}`,
              }),
          );
        this.target.value = draft.target;
        this.note.textContent += ' Retained choice restored; validation updates automatically.';
      } else
        this.error.textContent =
          'Retained choice could not be displayed. Cancel to release this review.';
    }
    if (!this.error.textContent) this.automatic.refresh();
    this.dialog.showModal();
    this.controls();
    this.owner.controls();
  }
  private selected() {
    return this.row?.occurrences.find((r) => r.id === this.root.value);
  }
  private choose() {
    const r = this.selected();
    this.current.textContent = r ? `Current pinned revision: ${r.current}` : '';
    options(
      this.target,
      (r?.choices ?? []).map((key) => ({
        id: key,
        label: this.row!.sources.find((s) => s.key === key)?.label ?? key,
      })),
      r?.current,
    );
    this.note.textContent = !r
      ? 'Open a project containing reusable subsystem occurrences to review an update.'
      : r.local
        ? 'Local variant: this review cannot overwrite its edits. Its source reference is historical ancestry.'
        : 'Choices are bundled offline revisions, with no inferred latest revision. Source changes use definition-local IDs; compatibility below uses the real placed occurrence IDs.';
  }
  private value(): SubsystemAdoptionEdit {
    return { root: this.root.value, target: this.target.value };
  }
  private edited() {
    this.token = null;
    this.results.replaceChildren();
    this.error.textContent = '';
    if (this.row && !this.composing)
      this.drafts.propose({ review: this.row.review, edit: this.value() });
    if (this.row && !this.composing) this.automatic.refresh();
    this.controls();
  }
  private controls() {
    this.dialog.setAttribute('aria-busy', String(this.automatic.busy));
    this.root.disabled = this.pending;
    this.target.disabled = this.pending || !!this.selected()?.local;
    this.applyButton.disabled =
      this.pending ||
      this.composing ||
      (!this.token && !this.automatic.busy) ||
      !this.selected() ||
      !!this.selected()?.local;
    this.cancelButton.disabled = this.pending || this.composing;
  }
  private async preview(current: () => boolean) {
    await this.drafts.drain();
    if (!this.row || !current()) return;
    const review = this.row.review;
    this.token = null;
    const reply = await send({
      type: 'subsystem_adoption',
      request: { operation: 'preview', review, edit: this.value() },
    });
    const row = reply.subsystem_adoption;
    if (!current()) return;
    if (this.row?.review !== review) return;
    if (!row || row.review !== review) throw new Error('No matching subsystem review returned');
    this.row = row;
    this.token = row.token;
    this.results.replaceChildren();
    if (row.summary) this.results.append(element('p', 'settings-note', row.summary));
    for (const change of row.changes) {
      const section = element('details', 'settings-form');
      section.open = true;
      section.append(element('summary', '', `${change.operation} · ${change.kind} · ${change.id}`));
      for (const [label, lines] of [
        ['Before', change.before],
        ['After', change.after],
      ] as const) {
        section.append(element('strong', '', label));
        for (const line of lines.length ? lines : ['Absent'])
          section.append(element('p', 'settings-note', line));
      }
      this.results.append(section);
    }
    const observations = element('details', 'settings-form');
    observations.open = true;
    observations.append(
      element('summary', '', 'Occurrence mappings, compatibility and wire numbers'),
    );
    for (const line of row.observations) observations.append(element('p', 'settings-note', line));
    this.results.append(observations);
    this.error.textContent = row.error ?? '';
  }
  private async commit() {
    await this.automatic.drain();
    if (!this.token) return;
    const token = this.token;
    this.token = null;
    const reply = await send({
      type: 'subsystem_adoption',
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
      type: 'subsystem_adoption',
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
