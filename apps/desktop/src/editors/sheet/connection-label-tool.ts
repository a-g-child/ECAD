import { AutomaticPreview } from '../../shared/tools/automatic-preview';
import type {
  PlacementContinuation,
  ContinuationCapture,
} from '../../shared/tools/placement-continuation';
/** Captured connection-label/profile authoring, complete previews and explicit geometry-only import review. */
import type { Context, Reply } from '../../bridge/types';
import type {
  LabelReview,
  LabelScene,
  ConnectorProfile,
  ConnectionLabel,
} from '../../bridge/connection-label-types';
import { element } from '../../shared/controls/ui';
import { dimension, readDimension, writeDimension } from '../../shared/controls/dimensions';
import { dialogFrame } from '../../shared/controls/dialog-frame';
import { send, inputId, errorText } from '../../bridge/transport';
import { ConnectorProfileControls, field, options } from './connector-profile-controls';
import { ConnectionLabelControls } from './connection-label-controls';
import { renderConnectionLabel } from './connection-label-render';
export class ConnectionLabelTool {
  private dialog = element('dialog', 'settings-dialog');
  private operation = element('select', 'property-input');
  private target = element('select', 'property-input');
  private copy = element('select', 'property-input');
  private name = element('input', 'property-input');
  private count = element('input', 'property-input');
  private source = element('textarea', 'property-input');
  private unit = element('input', 'property-input');
  private label = new ConnectionLabelControls(() => this.edited());
  private profile = new ConnectorProfileControls(() => this.edited());
  private note = element('div', 'settings-form');
  private error = element('p', 'settings-error');
  private automatic = new AutomaticPreview(
    (current) => this.preview(current),
    (error) => {
      this.token = null;
      this.error.textContent = errorText(error);
    },
    () => this.controls(),
  );
  private applyButton = element('button', 'plain', 'Apply connection label edit');
  private cancelButton = element('button', 'plain', 'Cancel');
  private anotherButton = element('button', 'plain', 'Place another');
  private capture: ContinuationCapture | null = null;
  private row: LabelReview | null = null;
  private token: string | null = null;
  private pending = false;
  private composing = false;
  private dirty = false;
  constructor(
    private owner: {
      continuation: PlacementContinuation;
      apply: (r: Reply) => Promise<void>;
      controls: () => void;
      status: (m: string, e?: boolean) => void;
    },
  ) {
    this.dialog.setAttribute('aria-label', 'Connection labels and profiles');
    this.error.setAttribute('role', 'alert');
    options(
      this.operation,
      [
        { id: 'label', label: 'Place or edit label' },
        { id: 'remove', label: 'Remove label' },
        { id: 'profile', label: 'New or copied profile' },
        { id: 'import', label: 'Import Pinout Generator document v1' },
        { id: 'device', label: 'Create real connector device' },
      ],
      'label',
    );
    const fields = element('div', 'settings-form');
    for (const [name, input] of [
      ['Connection label operation', this.operation],
      ['Existing connection label', this.target],
      ['Copy connector profile', this.copy],
      ['Connector designation', this.name],
      ['Real terminal count', this.count],
      ['Legacy document JSON', this.source],
      ['Schematic µm per source unit', this.unit],
    ] as const)
      field(fields, name, input);
    dimension(
      this.unit,
      'Schematic µm per source unit',
      this.unit.parentElement!.firstElementChild as HTMLElement,
    );
    this.source.rows = 6;
    this.source.spellcheck = false;
    this.source.wrap = 'off';
    this.operation.onchange = () => {
      this.show();
      this.edited(false);
    };
    this.target.onchange = () => {
      this.label.bind(
        this.row!,
        this.row!.labels.find((l) => l.id === this.target.value),
      );
      this.edited(false);
    };
    this.copy.onchange = () => {
      this.profile.bind(
        this.row!,
        this.row!.profiles.find((p) => p.key === this.copy.value),
      );
      this.edited(false);
    };
    for (const n of [this.name, this.count, this.source, this.unit])
      n.addEventListener('input', () => this.edited());
    this.applyButton.onclick = () => void this.work(() => this.commit());
    this.anotherButton.title =
      'Place this new label, then review another label for the same equipment.';
    this.anotherButton.onclick = () => void this.work(() => this.commit(true));
    this.anotherButton.addEventListener('keydown', (e) => {
      if ((e.repeat || e.isComposing) && ['Enter', ' '].includes(e.key)) e.preventDefault();
    });
    this.cancelButton.onclick = () => void this.work(() => this.cancel());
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
    this.dialog.addEventListener('cancel', (e) => {
      e.preventDefault();
      if (!this.pending && !this.composing) void this.work(() => this.cancel());
    });
    const actions = element('div', 'settings-actions');
    actions.append(this.applyButton, this.anotherButton, this.cancelButton);
    this.dialog.append(
      element('h2', '', 'Connection labels and profiles'),
      element(
        'p',
        'settings-note',
        'Labels show live electrical values. Map contacts explicitly to real terminals. Profile edits create a new local copy; existing labels keep their pinned profile. Legacy assignments are shown for review and are never applied to wiring.',
      ),
      fields,
      this.label.root,
      this.profile.root,
      this.note,
      this.error,
      actions,
    );
    dialogFrame(this.dialog, 'labels', this.applyButton, this.cancelButton);
    this.dialog.classList.add('review-dialog-wide');
    document.body.append(this.dialog);
  }
  get active() {
    return this.row !== null;
  }
  begin(row: LabelReview) {
    this.automatic.reset();
    this.capture = this.owner.continuation.capture();
    this.row = row;
    this.token = null;
    this.dirty = false;
    this.composing = false;
    this.operation.value = 'label';
    options(this.target, [
      { id: '', label: 'New label' },
      ...row.labels.map((l) => ({
        id: l.id,
        label: `${row.devices.find((d) => d.id === l.device)?.label ?? l.device} · ${l.id}`,
      })),
    ]);
    options(this.copy, [
      { id: '', label: 'Generic seven schematic' },
      ...row.profiles.map((p) => ({ id: p.key, label: `${p.name} · ${p.key}` })),
    ]);
    this.name.value = '-X1';
    this.count.value = '7';
    writeDimension(this.unit, '100');
    this.source.value = '';
    this.label.bind(row);
    this.profile.bind(row);
    this.note.replaceChildren();
    this.error.textContent = '';
    if (row.draft) {
      try {
        const d = row.draft;
        this.operation.value = String(d.kind);
        if (d.kind === 'label') {
          const l = d.label as ConnectionLabel;
          this.target.value = l.id === row.new_label ? '' : l.id;
          this.label.bind(row, l);
        } else if (d.kind === 'profile') this.profile.bind(row, d.profile as ConnectorProfile);
        else if (d.kind === 'import') {
          this.source.value = String(d.text ?? '');
          writeDimension(this.unit, String(d.micrometres_per_unit ?? ''));
        } else if (d.kind === 'device') {
          this.name.value = String(d.designation ?? '');
          this.count.value = String(d.contacts ?? '');
        } else if (d.kind === 'remove') this.target.value = String(d.id);
        this.dirty = true;
      } catch (e) {
        this.error.textContent = `Retained draft could not be displayed: ${errorText(e)}. Cancel to release it.`;
      }
    }
    this.show();
    this.dialog.showModal();
    if (!this.error.textContent) this.edited(false);
    else this.controls();
    this.owner.controls();
  }
  private show() {
    const op = this.operation.value;
    this.label.root.hidden = op !== 'label';
    this.profile.root.hidden = op !== 'profile';
    this.target.parentElement!.hidden = !['label', 'remove'].includes(op);
    this.copy.parentElement!.hidden = op !== 'profile';
    for (const n of [this.name, this.count]) n.parentElement!.hidden = op !== 'device';
    for (const n of [this.source, this.unit]) n.parentElement!.hidden = op !== 'import';
  }
  private edited(mark = true) {
    if (mark) this.dirty = true;
    this.token = null;
    this.note.replaceChildren();
    this.error.textContent = '';
    if (this.row && !this.composing) this.automatic.refresh();
    this.controls();
  }
  private controls() {
    this.dialog.setAttribute('aria-busy', String(this.automatic.busy));
    for (const n of this.dialog.querySelectorAll<HTMLInputElement | HTMLButtonElement>(
      'input,select,textarea,button',
    ))
      n.disabled = this.pending;
    for (const n of [this.operation, this.target, this.copy]) n.disabled ||= this.dirty;
    this.applyButton.disabled ||= this.composing || !this.token;
    this.anotherButton.hidden = this.operation.value !== 'label' || !!this.target.value;
    this.anotherButton.disabled ||= this.composing || !this.token || this.anotherButton.hidden;
  }
  private profileScene(p: ConnectorProfile): LabelScene {
    return {
      id: p.key,
      sheet: '',
      device: '',
      title: p.name,
      face: `${p.reference_face} reference · schematic, unverified`,
      composition: 'face',
      origin: [0, 0],
      outlines: p.outlines.map((path) =>
        path.map((p) => [Number(p[0]) / 1000, Number(p[1]) / 1000]),
      ),
      contacts: p.contacts.map((c) => ({
        id: c.id,
        identifier: c.identifier,
        position: [Number(c.position[0]) / 1000, Number(c.position[1]) / 1000],
        radius: Number(c.radius) / 1000,
        kind: c.kind,
        terminal: 'Unmapped',
        connections: [],
      })),
      colour: '#000000',
      width: 0.25,
      text_colour: '#000000',
      text_height: 2.5,
      font: 'sans-serif',
      text_format: {},
    };
  }
  private drawing(s: LabelScene) {
    const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
    svg.setAttribute('role', 'img');
    svg.setAttribute('aria-label', `Connection label preview ${s.title}`);
    svg.style.background = 'white';
    svg.style.width = '100%';
    svg.style.height = '320px';
    this.note.append(svg);
    const g = renderConnectionLabel(svg, s);
    const b = g.getBBox();
    svg.setAttribute(
      'viewBox',
      `${b.x - 5} ${b.y - 5} ${Math.max(10, b.width + 10)} ${Math.max(10, b.height + 10)}`,
    );
  }
  private async preview(current: () => boolean) {
    if (!this.row) return;
    this.token = null;
    this.note.replaceChildren();
    const review = this.row.review,
      op = this.operation.value;
    const edit =
      op === 'label'
        ? { kind: op, label: this.label.value() }
        : op === 'profile'
          ? { kind: op, profile: this.profile.value() }
          : op === 'device'
            ? { kind: op, designation: this.name.value, contacts: this.count.value }
            : op === 'import'
              ? {
                  kind: op,
                  text: this.source.value,
                  micrometres_per_unit: readDimension(this.unit),
                }
              : { kind: 'remove', id: this.target.value };
    const r = await send({
      type: 'connection_labels',
      request: { operation: 'preview', review, edit },
    });
    const row = r.connection_labels;
    if (!current() || this.row?.review !== review || row?.review !== review) return;
    this.token = row.token;
    this.note.replaceChildren(element('p', 'settings-note', row.summary ?? ''));
    for (const note of row.diagnostics) this.note.append(element('p', 'settings-note', note));
    if (row.candidate_profile) this.drawing(this.profileScene(row.candidate_profile));
    for (const [id, label, colour] of row.unapplied)
      this.note.append(
        element(
          'p',
          'settings-note',
          `Unapplied contact ${row.candidate_profile?.contacts.find((c) => c.id === id)?.identifier ?? id}: ${label || '(blank)'} · display colour ${colour}`,
        ),
      );
    if (row.presentation !== null && row.presentation !== undefined)
      this.note.append(
        element(
          'pre',
          'settings-note',
          `Unapplied legacy presentation: ${JSON.stringify(row.presentation, null, 2)}`,
        ),
      );
    if (op === 'label') {
      const id = this.label.value().id;
      const candidate = row.candidate?.find((s) => s.id === id);
      if (candidate) {
        this.drawing(candidate);
        this.note.append(
          element(
            'p',
            'settings-note',
            `${candidate.contacts.length} contacts · every attached end and every unmapped/unconnected contact retained`,
          ),
        );
      }
    }
  }
  private async commit(another = false) {
    if (!this.token) return;
    if (another && (this.operation.value !== 'label' || this.target.value)) return;
    const recipe = another ? structuredClone(this.label.value()) : null;
    const capture = this.capture;
    const r = await send({
      type: 'connection_labels',
      request: { operation: 'commit', token: this.token, input: inputId() },
    });
    this.clear();
    await this.owner.apply(r);
    if (recipe) {
      const next = this.owner.continuation.resume(capture, r);
      if (next) {
        const reply = await send({
          type: 'action',
          action: 'project.connection_labels.edit',
          context: next.context,
          input: inputId(),
        });
        await this.owner.apply(reply);
        if (this.row) {
          const row: LabelReview = this.row;
          this.target.value = '';
          this.label.bind(row, { ...recipe, id: row.new_label });
          this.edited(true);
        }
      }
    }
  }
  private async cancel() {
    this.automatic.reset();
    await this.automatic.drain();
    if (!this.row) return;
    const r = await send({
      type: 'connection_labels',
      request: { operation: 'cancel', review: this.row.review, input: inputId() },
    });
    this.clear();
    await this.owner.apply(r);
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
  async edit(context: Context, id: string) {
    try {
      const r = await send({
        type: 'action',
        action: 'project.connection_labels.edit',
        context,
        input: inputId(),
      });
      await this.owner.apply(r);
      if (this.row?.labels.some((l) => l.id === id)) {
        this.target.value = id;
        this.label.bind(
          this.row,
          this.row.labels.find((l) => l.id === id),
        );
        this.edited(false);
      }
    } catch (e) {
      this.owner.status(errorText(e), true);
    }
  }
  clear() {
    this.automatic.reset();
    this.row = null;
    this.capture = null;
    this.token = null;
    if (this.dialog.open) this.dialog.close();
    this.owner.controls();
  }
  key(e: KeyboardEvent) {
    if (e.isComposing || this.composing || e.repeat) return false;
    if (!this.active || e.key !== 'Escape' || this.pending) return false;
    e.preventDefault();
    void this.work(() => this.cancel());
    return true;
  }
}
