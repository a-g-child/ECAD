import { distinctChoiceLabels } from '../shared/controls/choice-labels';
import { AutomaticPreview } from '../shared/tools/automatic-preview';
import { dialogFrame } from '../shared/controls/dialog-frame';
import { TemplateFieldMappings } from '../shared/controls/template-field-mappings';
/** Explicit selected-sheet revision review; Rust retains the closed import and assignment edit. */
import type { Reply, SheetPreview, TemplateAdoptionRow } from '../bridge/types';
import { inputId, send, errorText } from '../bridge/transport';
import { element } from '../shared/controls/ui';
import { unitPresentation, formatLength, unitLabel } from '../shared/controls/dimensions';
import { SavedTemplateChooser, templateCaption } from '../shared/controls/saved-template-chooser';
import { paperBox, renderPaper } from '../paper';
import type { Shell } from './shell';

export class TemplateRevisionDialog {
  private dialog = element('dialog', 'settings-dialog revision-dialog review-dialog-wide');
  private family = element('select', 'property-input');
  private target = element('select', 'property-input');
  private chooser = new SavedTemplateChooser(this.target);
  private documents = element('div', 'settings-form');
  private owners = new Map<string, { check: HTMLInputElement; variant: HTMLSelectElement }>();
  private fieldMappings = new Map<string, TemplateFieldMappings>();
  private members = element('div', 'settings-form');
  private previews = element('div', 'settings-form');
  private message = element('p', 'settings-error');
  private warning = element('p', 'settings-note');
  private applyButton = element('button', 'plain', 'Apply template update');
  private closeButton = element('button', 'plain', 'Cancel');
  private row: TemplateAdoptionRow | null = null;
  private selections = new Map<string, { check: HTMLInputElement; variant: HTMLSelectElement }>();
  private token: string | null = null;
  private pending = false;
  private automatic = new AutomaticPreview(
    (current) => this.preview(current),
    (error) => {
      this.token = null;
      this.previews.replaceChildren();
      this.message.textContent = errorText(error);
    },
    () => this.controls(),
  );
  get active() {
    return this.dialog.open;
  }
  constructor(
    private shell: Shell,
    private apply: (reply: Reply) => Promise<void>,
  ) {
    this.dialog.setAttribute('aria-label', 'Review template revision');
    this.family.setAttribute('aria-label', 'Template family');
    this.target.setAttribute('aria-label', 'Target template revision');
    this.message.setAttribute('role', 'alert');
    const actions = element('div', 'settings-actions');
    actions.append(this.applyButton, this.closeButton);
    this.dialog.append(
      element('h2', '', 'Review template revision'),
      element(
        'p',
        'settings-note',
        'Choose a saved revision and the sheets to update. Changed inherited sheets become explicit pins. Document updates include all inheriting sheets and preserve inheritance. Explicit sheet overrides and creation defaults stay pinned unless selected separately. Sheet values and source placement are retained.',
      ),
      this.family,
      this.chooser.element,
      this.warning,
      this.documents,
      this.members,
      this.previews,
      this.message,
      actions,
    );
    dialogFrame(this.dialog, 'revisions', this.applyButton, this.closeButton);
    shell.app.append(this.dialog);
    this.family.addEventListener('change', () => this.targets());
    this.target.addEventListener('change', () => this.renderMembers());
    this.applyButton.addEventListener('click', () => void this.work(() => this.commit()));
    this.closeButton.addEventListener('click', () => void this.work(() => this.cancel()));
    this.dialog.addEventListener('cancel', (event) => {
      event.preventDefault();
      if (!this.pending) void this.work(() => this.cancel());
    });
  }
  open(row: TemplateAdoptionRow) {
    this.automatic.reset();
    this.row = row;
    this.warning.textContent = row.library_error ?? '';
    this.warning.hidden = !row.library_error;
    const families = new Map([
      ...row.members.map((m) => [m.current.definition, m.current.family] as const),
      ...row.documents.map((d) => [d.current.definition, d.current.family] as const),
    ]);
    const names = distinctChoiceLabels([...families.values()]);
    this.family.replaceChildren(
      ...[...families].map(([id], index) => {
        const option = element('option', '', names[index]);
        option.value = id;
        return option;
      }),
    );
    this.targets();
    this.dialog.showModal();
  }
  clear() {
    this.automatic.reset();
    this.dialog.close();
    this.row = null;
    this.token = null;
  }
  private targets() {
    const choices = this.row!.choices.filter((c) => c.definition === this.family.value);
    this.chooser.update(choices, choices.find((c) => c.new_assignments)?.key ?? '');
    this.renderMembers();
  }
  private renderMembers() {
    this.selections.clear();
    this.owners.clear();
    this.fieldMappings.clear();
    this.documents.replaceChildren();
    this.members.replaceChildren();
    const target = this.row!.choices.find((c) => c.key === this.target.value);
    const variants = this.row!.choices.filter(
      (c) =>
        c.definition === target?.definition && c.revision === target?.revision && c.new_assignments,
    );
    const variantSelect = (label: string, current: string) => {
      const select = element('select', 'property-input');
      select.setAttribute('aria-label', label);
      const missing = element('option', '', 'Choose target variant');
      missing.value = '';
      select.append(missing);
      const labels = distinctChoiceLabels(variants.map(templateCaption));
      for (const [index, choice] of variants.entries()) {
        const option = element('option', '', labels[index]);
        option.value = choice.variant;
        select.append(option);
      }
      select.value = variants.some((v) => v.variant === current) ? current : '';
      return select;
    };
    for (const owner of this.row!.documents.filter(
      (d) => d.current.definition === this.family.value,
    )) {
      const check = element('input');
      check.type = 'checkbox';
      check.setAttribute('aria-label', `Update document ${owner.label}`);
      const label = element('label', 'settings-field');
      label.append(
        check,
        element('span', '', `${owner.label} · ${owner.inheritors.length} inheriting sheets`),
      );
      const variant = variantSelect(
        `Document default variant ${owner.label}`,
        owner.current.variant,
      );
      const sync = () => {
        for (const id of owner.inheritors) {
          const selection = this.selections.get(id);
          if (selection && check.checked) selection.check.checked = true;
          this.fieldMappings.get(id)!.root.hidden = !selection?.check.checked;
        }
        this.invalidate();
      };
      check.addEventListener('change', sync);
      variant.addEventListener('change', () => this.invalidate());
      this.owners.set(owner.id, { check, variant });
      this.documents.append(
        label,
        element(
          'p',
          'settings-note',
          `Current default ${templateCaption(owner.current)}. Every inheritor must be reviewed; explicit overrides stay pinned unless checked below.`,
        ),
        variant,
      );
    }
    for (const member of this.row!.members.filter(
      (m) => m.current.definition === this.family.value,
    )) {
      const sheet = member.before.sheet;
      const check = element('input');
      check.type = 'checkbox';
      check.setAttribute('aria-label', `Update sheet ${sheet.number}`);
      const label = element('label', 'settings-field');
      label.append(
        check,
        element('span', '', `${sheet.number} · ${sheet.title} · ${member.document}`),
      );
      const note = element(
        'p',
        'settings-note',
        `Current ${templateCaption(member.current)} · ${member.inherited ? 'Inherited; individual updates create an override' : 'Explicit sheet pin'}`,
      );
      const variant = variantSelect(`Target variant for ${sheet.number}`, member.current.variant);
      const fieldHost = element('div');
      const mapFields = () => {
        const chosen = variants.find((v) => v.variant === variant.value);
        const fields = new TemplateFieldMappings(chosen, member.current, sheet.entries, () =>
          this.invalidate(),
        );
        fields.root.hidden = !check.checked;
        this.fieldMappings.set(sheet.id, fields);
        fieldHost.replaceChildren(fields.root);
      };
      check.addEventListener('change', () => {
        this.fieldMappings.get(sheet.id)!.root.hidden = !check.checked;
        this.invalidate();
      });
      variant.addEventListener('change', () => {
        mapFields();
        this.invalidate();
      });
      mapFields();
      this.selections.set(sheet.id, { check, variant });
      this.members.append(label, note, variant, fieldHost);
    }
    this.invalidate();
  }
  private invalidate() {
    this.token = null;
    this.previews.replaceChildren();
    this.message.textContent =
      'Select sheets to see the proposed update. Missing variants require an explicit choice.';
    this.automatic.reset();
    if (this.target.value && [...this.selections.values()].some((s) => s.check.checked))
      this.automatic.refresh();
    this.controls();
  }
  private controls() {
    this.dialog.setAttribute('aria-busy', String(this.automatic.busy));
    for (const field of this.dialog.querySelectorAll<
      HTMLInputElement | HTMLSelectElement | HTMLButtonElement
    >('input,select,button'))
      field.disabled = this.pending;
    this.applyButton.disabled =
      this.pending ||
      (!this.token && !this.automatic.busy) ||
      ![...this.selections.values()].some((s) => s.check.checked);
    for (const owner of this.row?.documents ?? [])
      if (this.owners.get(owner.id)?.check.checked)
        for (const id of owner.inheritors) {
          const selected = this.selections.get(id);
          if (selected) selected.check.disabled = true;
        }
  }
  private async preview(current: () => boolean) {
    if (!this.row || !current()) return;
    const mappings = [...this.selections]
      .filter(([, s]) => s.check.checked)
      .map(([sheet, s]) => ({
        sheet,
        variant: s.variant.value,
        values: this.fieldMappings.get(sheet)!.mappings(),
      }));
    const reply = await send({
      type: 'template_adoption',
      request: {
        operation: 'preview',
        review: this.row!.review,
        target: this.target.value,
        mappings,
        documents: [...this.owners]
          .filter(([, d]) => d.check.checked)
          .map(([document, d]) => ({ document, variant: d.variant.value })),
      },
    });
    if (!current()) return;
    const row = reply.template_adoption;
    if (!row) throw new Error('Missing template update preview');
    this.token = row.token;
    this.previews.replaceChildren();
    let overflow = 0;
    for (const after of row.updates) {
      const member = this.row!.members.find((m) => m.before.sheet.id === after.sheet.id)!;
      const pair = element('section', 'settings-form');
      pair.append(element('h3', '', `${after.sheet.number} · ${after.sheet.title}`));
      const layout = element('div', 'revision-previews');
      layout.append(
        this.paper(member.before, 'Current layout'),
        this.paper(after, 'Proposed layout'),
      );
      pair.append(layout);
      overflow += layout.querySelectorAll('.frame-overflow').length;
      const documentKey =
        row.document_updates.find(([id]) => id === member.document_id)?.[1] ?? member.current.key;
      const targetKey =
        after.sheet.template ??
        (after.sheet.inherited_variant
          ? [...documentKey.split(':').slice(0, 3), after.sheet.inherited_variant].join(':')
          : documentKey);
      pair.append(
        unitPresentation(element('p', 'settings-note'), (node) => {
          node.textContent = `Paper ${formatLength(member.before.sheet.width)} × ${formatLength(member.before.sheet.height)} → ${formatLength(after.sheet.width)} × ${formatLength(after.sheet.height)} ${unitLabel()}. Target ${this.captionForKey(targetKey)}. ${after.frame.title_block_too_small ? 'Title block cannot fit within the paper margins.' : ''}`;
        }),
      );
      this.previews.append(pair);
    }
    for (const [id, target] of row.document_updates) {
      const owner = this.row!.documents.find((d) => d.id === id)!;
      this.previews.append(
        element(
          'p',
          'settings-note',
          `Document ${owner.label}: ${templateCaption(owner.current)} → ${this.captionForKey(target)}. Inheritance is retained for all ${owner.inheritors.length} inheriting sheets.`,
        ),
      );
    }
    for (const list of row.drawing_lists)
      this.previews.append(
        element(
          'p',
          'settings-note',
          `Drawing list ${list.number}: capacity ${list.before_capacity} → ${list.after_capacity}; ${list.remaining} entries need more list pages. No pages are created automatically.`,
        ),
      );
    this.message.textContent = `${row.updates.length} selected sheets reviewed · ${overflow} text overflow markers across current and proposed layouts. Apply commits one undoable edit. Existing typed field bindings retain their project/document/sheet values; explicit field mappings are reviewed and unmatched sheet values are retained.`;
  }
  private captionForKey(key: string) {
    const saved = this.row?.choices.find((choice) => choice.key === key);
    return saved ? templateCaption(saved) : 'retained sheet template';
  }
  private paper(preview: SheetPreview, name: string) {
    const wrapper = element('div', 'sheet-draft-preview');
    wrapper.append(element('p', 'settings-note', name));
    const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
    svg.setAttribute('aria-label', `${name} for ${preview.sheet.number}`);
    renderPaper(svg, preview.sheet, preview.scene, preview.frame, preview.list);
    svg.setAttribute('viewBox', paperBox(preview.sheet, 1.25).join(' '));
    wrapper.append(svg);
    return wrapper;
  }
  private async commit() {
    await this.automatic.drain();
    if (!this.token) return;
    const reply = await send({
      type: 'template_adoption',
      request: { operation: 'commit', token: this.token, input: inputId() },
    });
    this.clear();
    await this.apply(reply);
    this.shell.canvas.focus();
  }
  private async cancel() {
    this.automatic.reset();
    await this.automatic.drain();
    const reply = await send({
      type: 'template_adoption',
      request: { operation: 'cancel', review: this.row!.review, input: inputId() },
    });
    this.clear();
    await this.apply(reply);
    this.shell.canvas.focus();
  }
  private async work(operation: () => Promise<void>) {
    if (this.pending) return;
    this.pending = true;
    this.controls();
    try {
      await operation();
    } catch (e) {
      this.token = null;
      this.previews.replaceChildren();
      this.message.textContent = errorText(e);
    } finally {
      this.pending = false;
      this.controls();
    }
  }
}
