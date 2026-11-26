import { dialogFrame } from '../../shared/controls/dialog-frame';
/** Explicit revision review retains captured mappings, latest previews and native cancellation guards. */
import type { Reply, SymbolAdoptionRow } from '../../bridge/types';
import { element } from '../../shared/controls/ui';
import { PreviewQueue } from '../../shared/tools/preview-queue';
import { send, inputId, errorText } from '../../bridge/transport';
import { formatLength, unitLabel } from '../../shared/controls/dimensions';
import { SymbolBodyPreview } from './symbol-body-preview';
import { paintAdoptionScene } from './symbol-adoption-scene';
export class SymbolRevisionTool {
  private dialog = element('dialog', 'settings-dialog symbol-revision-dialog review-dialog-wide');
  private target = element('select', 'property-input');
  private mappings = element('div', 'symbol-revision-mappings');
  private before = new SymbolBodyPreview();
  private after = new SymbolBodyPreview();
  private scene = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
  private error = element('p', 'settings-error');
  private message = element('p', 'settings-note');
  private adopt = element('button', 'plain', 'Adopt selected revision');
  private cancel = element('button', 'plain', 'Cancel');
  private row: SymbolAdoptionRow | null = null;
  private token: string | null = null;
  private committing = false;
  private fields: { symbol: string; pin: string; input: HTMLSelectElement }[] = [];
  private previews: PreviewQueue<object, Reply>;
  get active() {
    return this.row !== null;
  }
  constructor(
    private owner: {
      apply: (reply: Reply) => Promise<void>;
      controls: () => void;
      status: (message: string, error?: boolean) => void;
      cancel: () => void;
    },
  ) {
    this.dialog.setAttribute('aria-label', 'Review symbol revision');
    this.target.setAttribute('aria-label', 'Target symbol revision');
    this.target.addEventListener('change', () => this.choose());
    this.scene.classList.add('symbol-adoption-scene');
    this.scene.setAttribute('role', 'img');
    this.error.setAttribute('role', 'alert');
    const actions = element('div', 'settings-actions');
    actions.append(this.cancel, this.adopt);
    this.scene.setAttribute('aria-label', 'Proposed symbol and wire layout');
    const bodies = element('div', 'symbol-revision-previews');
    bodies.append(this.before.root, this.after.root);
    this.dialog.append(
      element('h2', '', 'Review symbol revision'),
      this.message,
      this.target,
      bodies,
      this.mappings,
      element(
        'p',
        'settings-note',
        'Retained pins start with their existing real-terminal mappings. Choose terminals for added pins. Devices, terminals and conductors stay unchanged.',
      ),
      this.scene,
      this.error,
      actions,
    );
    dialogFrame(this.dialog, 'revisions', this.adopt, this.cancel);
    this.cancel.addEventListener('click', () => this.owner.cancel());
    this.dialog.addEventListener('cancel', (e) => {
      e.preventDefault();
      if (!this.committing) this.owner.cancel();
    });
    this.adopt.addEventListener('click', () => void this.commit());
    this.previews = new PreviewQueue(
      send,
      (reply) => {
        if (!reply.symbol_adoption) throw new Error('Missing symbol update preview');
        this.token = reply.symbol_adoption.token;
        paintAdoptionScene(this.scene, reply.symbol_adoption.scene);
        this.error.textContent = '';
        this.message.textContent = `${this.row!.message} ${this.row!.members.length} selected symbols · ${reply.symbol_adoption.routes} connected paths adjusted. Other representations stay pinned.`;
      },
      (e) => {
        this.token = null;
        this.scene.replaceChildren();
        this.error.textContent = errorText(e);
      },
      () => this.controls(),
    );
  }
  begin(row: SymbolAdoptionRow) {
    this.clear();
    this.row = row;
    this.message.textContent = row.message;
    this.target.replaceChildren();
    for (const choice of row.choices) {
      const option = element(
        'option',
        '',
        `${choice.body.name} · ${choice.number ? `Revision ${choice.number}` : choice.body.key.slice(-6)} · ${choice.source}${choice.recommended ? ' · Recommended' : ''}`,
      );
      option.value = choice.body.key;
      this.target.append(option);
    }
    document.body.append(this.dialog);
    this.dialog.showModal();
    this.choose();
    this.owner.controls();
    this.target.focus();
  }
  clear() {
    this.previews?.reset();
    this.row = null;
    this.token = null;
    this.fields = [];
    this.dialog.close();
    this.dialog.remove();
    this.committing = false;
  }
  private controls() {
    this.adopt.disabled = this.committing || this.previews.busy || !this.token;
    this.cancel.disabled = this.committing;
    this.target.disabled = this.committing;
    for (const field of this.fields) field.input.disabled = this.committing;
  }
  private choose() {
    if (!this.row) return;
    this.token = null;
    this.fields = [];
    this.mappings.replaceChildren();
    this.scene.replaceChildren();
    const choice = this.row.choices.find((c) => c.body.key === this.target.value);
    this.before.render(
      this.row.members[0]?.current,
      false,
      'Current saved artwork (first selected symbol)',
    );
    this.after.render(choice?.body, false, 'Target saved artwork');
    if (!choice) {
      this.error.textContent =
        'No other revision is available. Save or load a revision of this definition first.';
      this.controls();
      return;
    }
    for (const [index, member] of this.row.members.entries()) {
      const name = `${member.designation}${this.row.members.filter((m) => m.designation === member.designation).length > 1 ? ` (selection ${index + 1})` : ''}`;
      const group = element('fieldset');
      group.append(
        element(
          'legend',
          '',
          `${name} · Current ${member.current.name} / ${member.current.key.slice(-6)}`,
        ),
      );
      const removed = member.current.pins.filter(
        (p) => !choice.body.pins.some((n) => n.id === p.id),
      );
      if (removed.length)
        group.append(
          element(
            'p',
            'settings-note',
            `Removed pins: ${removed.map((p) => p.label).join(', ')}. Assign their terminals explicitly to replacement pins.`,
          ),
        );
      const table = element('table', 'symbol-library-list');
      const head = element('tr');
      for (const title of ['Target pin', 'Change', 'Local position', 'Real terminal'])
        head.append(element('th', '', title));
      table.append(head);
      for (const pin of choice.body.pins) {
        const old = member.current.pins.find((p) => p.id === pin.id),
          binding = member.pins.find((p) => p.pin === pin.id);
        const changes = old
          ? [
              ...(old.label !== pin.label ? [`${old.label} → ${pin.label}`] : []),
              ...(old.position.some((v, i) => v !== pin.position[i]) ? ['Moved'] : []),
              ...(old.marker !== pin.marker ? ['Connector style changed'] : []),
              ...(JSON.stringify(old.label_offset) !== JSON.stringify(pin.label_offset)
                ? ['Identifier moved']
                : []),
              ...(old.facing !== pin.facing || old.lead_length !== pin.lead_length
                ? ['Lead changed']
                : []),
            ]
          : ['Added'];
        const input = element('select', 'property-input');
        input.setAttribute('aria-label', `Terminal for ${name} pin ${pin.label}`);
        const blank = element('option', '', 'Choose terminal');
        blank.value = '';
        input.append(blank);
        for (const terminal of member.terminals) {
          const option = element('option', '', `Terminal ${terminal.number}`);
          option.value = terminal.id;
          input.append(option);
        }
        input.value = binding?.terminal ?? '';
        input.addEventListener('change', () => this.propose());
        this.fields.push({ symbol: member.id, pin: pin.id, input });
        const tr = element('tr');
        tr.append(
          element('td', '', pin.label),
          element('td', '', changes.join(' · ') || 'Retained'),
          element(
            'td',
            '',
            `${pin.position.map((v) => formatLength(v)).join(', ')} ${unitLabel()}`,
          ),
        );
        const cell = element('td');
        cell.append(input);
        tr.append(cell);
        table.append(tr);
      }
      group.append(table);
      this.mappings.append(group);
    }
    this.propose();
  }
  private propose() {
    if (!this.row) return;
    this.token = null;
    this.error.textContent = 'Validating the proposed revision and connected paths…';
    this.previews.propose({
      type: 'symbol_adoption',
      request: {
        operation: 'preview',
        review: this.row.review,
        target: this.target.value,
        mappings: this.fields.map((f) => ({
          symbol: f.symbol,
          pin: f.pin,
          terminal: f.input.value || null,
        })),
      },
    });
    this.controls();
  }
  private async commit() {
    await this.previews.drain();
    if (!this.token || this.committing) return;
    this.committing = true;
    this.controls();
    try {
      const reply = await send({
        type: 'symbol_adoption',
        request: { operation: 'commit', token: this.token, input: inputId() },
      });
      this.clear();
      await this.owner.apply(reply);
      this.owner.status('Selected symbol revisions updated · electrical connections retained');
    } catch (e) {
      this.token = null;
      this.error.textContent = errorText(e);
    } finally {
      this.committing = false;
      this.controls();
      this.owner.controls();
    }
  }
}
