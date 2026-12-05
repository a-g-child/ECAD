/** Ordered canvas picks for straight sheet artwork, with one optional dimension. */
import { send, inputId, errorText } from '../../bridge/transport';
import type { Reply } from '../../bridge/types';
import type { DrawingCanvas } from '../../canvas';
import type { Shell } from '../../workspace/shell';
import { element } from '../../shared/controls/ui';
import { dimension, readDimension, writeDimension } from '../../shared/controls/dimensions';

type Pick = [string | null, [string, string]];
const settings: Record<string, { field?: string; first: string; second: string }> = {
  'drawing.line.trim': {
    first: 'Pick the portion of the line to remove.',
    second: 'Pick the crossing boundary.',
  },
  'drawing.line.extend': {
    first: 'Pick the line to extend.',
    second: 'Pick the boundary beyond its endpoint.',
  },
  'drawing.line.chamfer': {
    field: 'Setback',
    first: 'Pick the side of the first line to keep.',
    second: 'Pick the side of the second line to keep.',
  },
  'drawing.line.fillet': {
    field: 'Radius',
    first: 'Pick the side of the first line to keep.',
    second: 'Pick the side of the second line to keep.',
  },
  'drawing.line.offset': {
    field: 'Distance',
    first: 'Pick the line to copy.',
    second: 'Click the side for the parallel copy.',
  },
};
export class LineModifyTool {
  action = '';
  private session = '';
  private first?: Pick;
  private second?: Pick;
  private version = 0;
  private token = '';
  private busy = false;
  private panel = element('div', 'live-dimensions');
  private field = element('input', 'property-input');
  private label = element('label');
  private caption = element('span');
  private applyButton = element('button', 'plain', 'Apply');
  constructor(
    private owner: {
      shell: Shell;
      drawing: DrawingCanvas;
      apply: (r: Reply) => Promise<void>;
      status: (s: string, error?: boolean) => void;
      controls: () => void;
      cancel: () => void;
    },
  ) {
    this.label.append(this.caption, this.field);
    this.panel.append(this.label, this.applyButton);
    this.panel.setAttribute('role', 'group');
    this.panel.setAttribute('aria-label', 'Line modification');
    this.applyButton.onclick = () => void this.commit();
    this.field.oninput = () => void this.preview();
    this.field.onfocus = () => this.field.select();
    this.panel.addEventListener('keydown', (e) => {
      if (this.key(e)) e.stopPropagation();
    });
    owner.shell.svg.addEventListener('pointerdown', (e) => this.pick(e), true);
  }
  get active() {
    return !!this.session;
  }
  begin(action: string, session: string) {
    if (this.session === session) return;
    this.clear();
    this.session = session;
    this.action = action;
    const name = settings[action].field;
    this.label.hidden = !name;
    if (name) {
      dimension(this.field, name + ' (µm)', this.caption);
      writeDimension(this.field, '2000');
    }
    this.owner.shell.canvas.focus();
    this.owner.status(settings[action].first);
    this.owner.controls();
  }
  private pick(e: PointerEvent) {
    if (!this.active || e.button !== 0) return;
    e.preventDefault();
    e.stopImmediatePropagation();
    if (this.busy) return;
    this.owner.shell.canvas.focus();
    const { drawing, shell } = this.owner;
    const position = drawing.pointerPosition(e);
    if (!position) return;
    const free = !!this.first && this.action === 'drawing.line.offset';
    const node = (e.target as Element).closest<SVGElement>('[data-object]');
    const id = free ? null : drawing.straightLineId(node?.dataset.object);
    if (!free && !id) {
      this.owner.status('Pick a straight graphical line.', true);
      return;
    }
    const pick: Pick = [id, [position.x, position.y]];
    if (!this.first) {
      this.first = pick;
      node?.classList.add('sheet-snap-source');
      shell.svg.after(this.panel);
      this.applyButton.disabled = true;
      this.panel.hidden = !settings[this.action].field;
      this.panel.style.left = Math.max(4, Math.min(e.clientX + 14, innerWidth - 220)) + 'px';
      this.panel.style.top = Math.max(4, e.clientY - 50) + 'px';
      this.owner.status(settings[this.action].second);
    } else {
      this.second = pick;
      this.panel.hidden = false;
      void this.preview();
    }
  }
  private async preview() {
    const version = ++this.version;
    this.token = '';
    this.applyButton.disabled = true;
    if (!this.first || !this.second || this.busy) return;
    try {
      const distance = settings[this.action].field ? readDimension(this.field) : '0';
      const reply = await send({
        type: 'preview_line_modification',
        session: this.session,
        first: this.first,
        second: this.second,
        distance,
      });
      if (version !== this.version || !reply.line_preview) return;
      this.owner.drawing.preview(reply.line_preview.scene);
      this.token = reply.line_preview.token;
      this.applyButton.disabled = false;
      this.owner.status('Press Enter to apply, or Escape to cancel.');
    } catch (error) {
      if (version !== this.version) return;
      this.owner.drawing.clearPreview();
      this.owner.status(errorText(error), true);
    }
  }
  private async commit() {
    if (!this.token || this.busy) return;
    this.busy = true;
    this.applyButton.disabled = true;
    this.field.disabled = true;
    try {
      const reply = await send({
        type: 'commit_line_modification',
        token: this.token,
        input: inputId(),
      });
      const distance = settings[this.action].field ? readDimension(this.field) : null;
      await this.owner.apply(reply);
      if (distance) writeDimension(this.field, distance);
      this.owner.shell.canvas.focus();
      this.owner.status(settings[this.action].first + ' Escape to finish.');
    } catch (error) {
      this.token = '';
      this.owner.status(errorText(error), true);
    } finally {
      this.busy = false;
      this.field.disabled = false;
    }
  }
  key(e: KeyboardEvent) {
    if (!this.active || e.isComposing || e.ctrlKey || e.metaKey || e.altKey) return false;
    if (e.key === 'Escape' || e.key === 'Enter') {
      e.preventDefault();
      if (!e.repeat && !this.busy) {
        if (e.key === 'Escape') this.owner.cancel();
        else void this.commit();
      }
      return true;
    }
    if (!this.first || !settings[this.action].field || this.panel.contains(e.target as Node))
      return false;
    if (e.key === 'Tab') {
      e.preventDefault();
      this.field.focus();
      return true;
    }
    if (/^[.0-9]$/.test(e.key)) {
      e.preventDefault();
      this.field.focus();
      this.field.value = e.key;
      this.field.dispatchEvent(new Event('input'));
      return true;
    }
    return false;
  }
  private resetPicks() {
    this.version++;
    this.token = '';
    this.first = this.second = undefined;
    this.panel.remove();
    this.owner.drawing.clearPreview();
  }
  clear() {
    if (this.active) this.resetPicks();
    this.session = this.action = '';
  }
}
