import { AutomaticPreview } from '../../shared/tools/automatic-preview';
import { hierarchyChoicePaths } from './hierarchy-choice-paths';
import { distinctChoiceLabels } from '../../shared/controls/choice-labels';
/** Captured hierarchy authoring and real-cable inspection, using the shared Rust action stream. */
import type { Context, Reply } from '../../bridge/types';
import type { HierarchyReview, HierarchyScene } from '../../bridge/hierarchy-types';
import { closeButton, element } from '../../shared/controls/ui';
import { dialogFrame } from '../../shared/controls/dialog-frame';
import { send, inputId, errorText } from '../../bridge/transport';
import {
  unitPresentation,
  formatLength,
  unitLabel,
  formatCoordinates,
} from '../../shared/controls/dimensions';
import { HierarchyLayoutControls } from './hierarchy-layout-controls';
export class HierarchyTool {
  private dialog = element('dialog', 'settings-dialog');
  private info = element('dialog', 'settings-dialog');
  private operation = element('select', 'property-input');
  private sheet = element('select', 'property-input');
  private name = element('input', 'property-input');
  private scope = element('select', 'property-input');
  private terminal = element('select', 'property-input');
  private port = element('select', 'property-input');
  private device = element('select', 'property-input');
  private layout = new HierarchyLayoutControls(() => this.edited());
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
  private applyButton = element('button', 'plain', 'Apply hierarchy edit');
  private cancelButton = element('button', 'plain', 'Cancel');
  private row: HierarchyReview | null = null;
  private token: string | null = null;
  private dirty = false;
  private pending = false;
  private composing = false;
  constructor(
    private owner: {
      apply: (r: Reply) => Promise<void>;
      controls: () => void;
      status: (m: string, e?: boolean) => void;
    },
  ) {
    this.dialog.setAttribute('aria-label', 'Hierarchy overview and detail');
    this.info.setAttribute('aria-label', 'Cable overview detail');
    this.error.setAttribute('role', 'alert');
    for (const [value, label] of [
      ['layout', 'Sheet layout'],
      ['subsystem', 'New subsystem'],
      ['port', 'Expose terminal'],
      ['remove_port', 'Remove interface'],
      ['move_device', 'Move device'],
      ['remove_layout', 'Remove sheet layout'],
    ]) {
      const o = element('option', '', label);
      o.value = value;
      this.operation.append(o);
    }
    const fields = element('div', 'settings-form');
    for (const [label, input] of [
      ['Hierarchy operation', this.operation],
      ['Hierarchy sheet', this.sheet],
      ['Hierarchy name', this.name],
      ['Hierarchy subsystem', this.scope],
      ['Hierarchy terminal', this.terminal],
      ['Hierarchy interface', this.port],
      ['Hierarchy device', this.device],
    ] as const) {
      input.setAttribute('aria-label', label);
      const field = element('label', 'settings-field');
      field.append(element('span', '', label), input);
      fields.append(field);
      input.addEventListener(input === this.name ? 'input' : 'change', () => {
        this.edited(input !== this.operation && input !== this.sheet);
        if (input === this.operation) this.showFields();
        if (input === this.sheet && this.row) this.layout.bind(this.row, this.sheet.value);
      });
    }
    this.applyButton.onclick = () => void this.work(() => this.commit());
    this.cancelButton.onclick = () => void this.work(() => this.cancel());
    this.dialog.addEventListener('compositionstart', () => {
      this.composing = true;
      this.token = null;
      this.automatic.reset();
      this.controls();
    });
    this.dialog.addEventListener('compositionend', () => {
      this.composing = false;
      this.edited(false);
    });
    this.dialog.addEventListener('cancel', (e) => {
      e.preventDefault();
      if (!this.pending && !this.composing) void this.work(() => this.cancel());
    });
    const actions = element('div', 'settings-actions');
    actions.append(this.applyButton, this.cancelButton);
    this.dialog.append(
      element('h2', '', 'Hierarchy overview and detail'),
      element(
        'p',
        'settings-note',
        'Place real occurrences on schematic sheets. Configure the detail sheet’s functional scope before linking it. Cable paths and sheet navigation do not create electrical connections.',
      ),
      fields,
      this.layout.root,
      this.note,
      this.error,
      actions,
    );
    dialogFrame(this.dialog, 'hierarchy', this.applyButton, this.cancelButton);
    this.dialog.classList.add('review-dialog-wide');
    document.body.append(this.dialog, this.info);
  }
  get active() {
    return this.row !== null;
  }
  private options(input: HTMLSelectElement, choices: { id: string; label: string }[], value = '') {
    input.replaceChildren();
    const labels = distinctChoiceLabels(choices.map((c) => c.label));
    input.append(new Option(input === this.scope ? 'Project root' : 'Choose…', ''));
    for (const [index, item] of choices.entries()) {
      const o = element('option', '', labels[index]);
      o.value = item.id;
      input.append(o);
    }
    input.value = value;
  }
  begin(review: HierarchyReview) {
    const row = hierarchyChoicePaths(review);
    this.row = row;
    this.token = null;
    this.dirty = false;
    this.composing = false;
    this.operation.value = 'layout';
    this.options(
      this.sheet,
      row.sheets.filter((s) => s.schematic),
      row.selected_sheet ?? row.sheets.find((s) => s.schematic)?.id ?? '',
    );
    this.options(this.scope, row.subsystems);
    this.options(this.terminal, row.terminals);
    this.options(this.port, row.ports);
    this.options(this.device, row.devices);
    const target = row.selected_object;
    if (target?.kind === 'device' && row.devices.some((d) => d.id === target.id)) {
      this.operation.value = 'move_device';
      this.device.value = target.id;
      this.scope.value = row.devices.find((d) => d.id === target.id)?.scope ?? '';
    } else if (target?.kind === 'terminal' && row.terminals.some((t) => t.id === target.id)) {
      this.operation.value = 'port';
      this.terminal.value = target.id;
      this.scope.value = row.terminals.find((t) => t.id === target.id)?.scope ?? '';
    } else if (target?.kind === 'port' && row.ports.some((p) => p.id === target.id)) {
      this.operation.value = 'remove_port';
      this.port.value = target.id;
    }
    this.name.value = '';
    this.layout.bind(row, this.sheet.value);
    this.note.replaceChildren();
    this.error.textContent = '';
    this.showFields();
    this.dialog.showModal();
    this.edited(false);
    this.owner.controls();
  }
  private showFields() {
    const op = this.operation.value;
    this.layout.root.hidden = op !== 'layout';
    this.sheet.parentElement!.hidden = !['layout', 'remove_layout'].includes(op);
    this.name.parentElement!.hidden = !['subsystem', 'port'].includes(op);
    this.scope.parentElement!.hidden = !['subsystem', 'port', 'move_device'].includes(op);
    this.terminal.parentElement!.hidden = op !== 'port';
    this.port.parentElement!.hidden = op !== 'remove_port';
    this.device.parentElement!.hidden = op !== 'move_device';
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
    for (const input of [
      this.operation,
      this.sheet,
      this.name,
      this.scope,
      this.terminal,
      this.port,
      this.device,
    ])
      input.disabled = this.pending;
    this.operation.disabled ||= this.dirty;
    this.sheet.disabled ||= this.dirty;
    this.layout.controls(this.pending);
    this.applyButton.disabled = this.pending || this.composing || !this.token;
    this.cancelButton.disabled = this.pending || this.composing;
  }
  private async preview(current: () => boolean) {
    if (!this.row) return;
    this.token = null;
    const review = this.row.review;
    const op = this.operation.value;
    const edit =
      op === 'layout'
        ? { kind: op, layout: this.layout.layout() }
        : op === 'remove_layout'
          ? { kind: op, sheet: this.sheet.value }
          : op === 'subsystem'
            ? { kind: op, name: this.name.value, parent: this.scope.value || null }
            : op === 'port'
              ? {
                  kind: op,
                  name: this.name.value,
                  subsystem: this.scope.value,
                  terminal: this.terminal.value,
                }
              : op === 'move_device'
                ? { kind: op, device: this.device.value, subsystem: this.scope.value || null }
                : { kind: 'remove_port', port: this.port.value };
    const r = await send({ type: 'hierarchy', request: { operation: 'preview', review, edit } });
    if (!current() || this.row?.review !== review || r.hierarchy?.review !== review) return;
    this.token = r.hierarchy.token;
    this.note.replaceChildren(element('p', 'settings-note', r.hierarchy.summary ?? ''));
    for (const [label, layouts] of [
      ['Before', this.row.layouts],
      ['After', r.hierarchy.candidate ?? []],
    ] as const) {
      this.note.append(element('h3', '', label));
      for (const l of layouts) {
        this.note.append(
          element(
            'p',
            'settings-note',
            `Sheet ${this.row.sheets.find((s) => s.id === l.sheet)?.label ?? l.sheet} · Scope ${l.scope ?? 'Project root'} · ${l.nodes.length} placements · ${l.cables.length} cable overviews · ${l.details.length} detail links · ${l.continuations.length} continuations`,
          ),
        );
        for (const n of l.nodes)
          this.note.append(
            unitPresentation(element('p', 'settings-note'), (node) => {
              node.textContent = `${n.target}: X ${formatLength(n.position[0])} ${unitLabel()}, Y ${formatLength(n.position[1])} ${unitLabel()}`;
            }),
          );
        for (const cable of l.cables)
          this.note.append(
            unitPresentation(element('p', 'settings-note'), (node) => {
              node.textContent = `Cable ${cable.cable} · bends ${cable.bends.length ? formatCoordinates(cable.bends) + ' ' + unitLabel() : 'straight'}`;
            }),
          );
        for (const link of l.details)
          this.note.append(
            element('p', 'settings-note', `Subsystem ${link.subsystem} → sheet ${link.sheet}`),
          );
        for (const link of l.continuations)
          this.note.append(
            unitPresentation(element('p', 'settings-note'), (node) => {
              node.textContent = `Interface ${link.port} → sheet ${link.sheet}, interface ${link.target_port} · X ${formatLength(link.position[0])} ${unitLabel()}, Y ${formatLength(link.position[1])} ${unitLabel()}`;
            }),
          );
      }
    }
  }
  private async commit() {
    if (!this.row || !this.token) return;
    const r = await send({
      type: 'hierarchy',
      request: { operation: 'commit', token: this.token, input: inputId() },
    });
    this.clear();
    await this.owner.apply(r);
  }
  private async cancel() {
    this.automatic.reset();
    await this.automatic.drain();
    if (!this.row) return;
    const r = await send({
      type: 'hierarchy',
      request: { operation: 'cancel', review: this.row.review, input: inputId() },
    });
    this.clear();
    await this.owner.apply(r);
  }
  private async work(run: () => Promise<void>) {
    if (this.pending) return;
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
  async follow(context: Context, kind: string, id: string, sheet?: string, route?: string) {
    try {
      const r = await send({
        type: 'hierarchy',
        request: {
          operation: 'follow',
          context,
          kind,
          id,
          sheet: sheet ?? null,
          route: route ?? null,
          input: inputId(),
        },
      });
      this.info.close();
      await this.owner.apply(r);
    } catch (e) {
      this.owner.status(errorText(e), true);
    }
  }
  inspect(context: Context, scene: HierarchyScene, cable: HierarchyScene['cables'][number]) {
    if (scene.sheet !== context.sheet) return;
    const header = element('header', 'settings-header');
    const close = closeButton();
    close.onclick = () => this.info.close();
    header.append(element('h2', '', `${cable.label} · ${cable.ends[0]} → ${cable.ends[1]}`), close);
    this.info.replaceChildren(
      header,
      element(
        'p',
        'settings-note',
        `${cable.cores.length} real cores · ${cable.pairs} pairs · ${cable.screens} screens · ${cable.bonds} screen bonds`,
      ),
    );
    const action = (name: string, id: string, target: { kind: string; id: string }) => {
      const b = element('button', 'plain', name);
      b.onclick = () => {
        b.disabled = true;
        void send({
          type: 'action',
          action: id,
          input: inputId(),
          context: { ...context, selection: [target] },
        })
          .then(async (r) => {
            this.info.close();
            await this.owner.apply(r);
          })
          .catch((e) => this.owner.status(errorText(e), true))
          .finally(() => (b.disabled = false));
      };
      return b;
    };
    this.info.append(
      action('Edit cable and construction', 'project.cables.edit', { kind: 'cable', id: cable.id }),
    );
    for (const core of cable.cores) {
      const box = element('fieldset');
      box.append(
        element('legend', '', core.number ?? core.id),
        element('p', '', `A: ${core.ends[0]} → B: ${core.ends[1]}`),
        action(`Review endpoints ${core.number ?? core.id}`, 'drawing.conductor.termination', {
          kind: 'conductor',
          id: core.id,
        }),
      );
      for (const loc of core.locations) {
        const b = element('button', 'plain', `Open core placement · ${loc.label}`);
        b.onclick = () => void this.follow(context, 'core', core.id, loc.sheet, loc.route);
        box.append(b);
      }
      this.info.append(box);
    }
    if (!cable.cores.length)
      this.info.append(
        element('p', 'settings-note', 'Empty cable assembly · no conductors are invented'),
      );
    this.info.showModal();
  }
  clear() {
    this.automatic.reset();
    this.row = null;
    this.token = null;
    if (this.dialog.open) this.dialog.close();
    if (this.info.open) this.info.close();
    this.owner.controls();
  }
  key(e: KeyboardEvent) {
    if (e.isComposing || this.composing) return false;
    if (this.info.open && e.key === 'Escape') {
      e.preventDefault();
      this.info.close();
      return true;
    }
    if (!this.active || e.key !== 'Escape' || this.pending) return false;
    e.preventDefault();
    void this.work(() => this.cancel());
    return true;
  }
}
