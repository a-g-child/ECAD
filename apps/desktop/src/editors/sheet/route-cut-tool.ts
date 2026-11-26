/** Apply an undoable electrical section cut; the bridge owns the closed validated proposal. */
import type { Reply } from '../../bridge/types';
import type { DrawingCanvas } from '../../canvas';
import type { Shell } from '../../workspace/shell';
import { element } from '../../shared/controls/ui';
import { CanvasToolPanel } from '../../shared/tools/canvas-tool-panel';
import { send, inputId, errorText } from '../../bridge/transport';
export class RouteCutTool {
  active = false;
  private row: NonNullable<Reply['route_cut']> | null = null;
  private generation = 0;
  private busy = false;
  private error = '';
  private bar = element('div', 'move-bar route-cut-bar moving');
  private notices = element('ul', 'route-cut-notices');
  private remove = element('button', 'plain', 'Delete section');
  private cancelButton = element('button', 'plain', 'Cancel');
  private panel: CanvasToolPanel;
  constructor(
    private owner: {
      shell: Shell;
      drawing: DrawingCanvas;
      apply: (reply: Reply) => Promise<void>;
      controls: () => void;
      status: (message: string, error?: boolean) => void;
      cancel: () => void;
    },
  ) {
    this.bar.addEventListener('keydown', (event) => {
      if (event.key === 'Escape' && !event.isComposing) {
        this.key(event);
        event.stopPropagation();
      }
    });
    this.remove.addEventListener('click', () => void this.commit());
    this.cancelButton.addEventListener('click', () => {
      if (!this.busy) owner.cancel();
    });
    this.panel = new CanvasToolPanel(this.bar, {
      content: [this.notices],
      actions: [this.remove, this.cancelButton],
      hint: 'Enter: Delete section · Escape: Cancel · One undo step',
    });
    owner.shell.placement.append(this.bar);
    this.controls();
  }
  async begin(row: NonNullable<Reply['route_cut']>) {
    this.clear();
    this.row = row;
    this.active = true;
    this.notices.replaceChildren(...row.notices.map((text) => element('li', '', text)));
    this.notices.hidden = row.notices.length === 0;
    this.owner.drawing.previewReplacement(row.pieces, row.removed);
    this.controls();
    await this.commit();
  }
  private controls() {
    this.bar.hidden = !this.active || !this.error;
    this.owner.shell.placement.classList.toggle('route-cut-active', this.active);
    this.owner.shell.inspector.inert = this.active;
    this.remove.disabled = !this.row || this.busy;
    this.cancelButton.disabled = this.busy;
    this.panel.update({
      active: this.active,
      stage: this.busy ? 'Deleting wire section' : 'Wire cut could not be applied',
      instruction: `Delete section ${(this.row?.index ?? 0) + 1}. ${this.row?.pieces.length ?? 0} drawn pieces remain in this view, with surviving geometry fixed.`,
      error: this.error,
      feedback:
        'Preview only · Electrical continuity across this gap will be removed. Any new open ends remain unresolved.',
    });
    this.owner.controls();
  }
  private async commit() {
    if (!this.active || !this.row || this.remove.disabled) return;
    const generation = this.generation;
    this.busy = true;
    this.error = '';
    this.controls();
    try {
      const reply = await send({
        type: 'commit_route_cut',
        token: this.row.token,
        // Delete is the explicit instruction; consequences are undoable and reported after success.
        acknowledged: true,
        input: inputId(),
      });
      if (generation !== this.generation) return;
      const notices = this.row.notices;
      this.clear();
      await this.owner.apply(reply);
      this.owner.status(
        `Wire section deleted · one undo operation${notices.length ? ` · ${notices.join(' ')}` : ''}`,
      );
      this.owner.shell.canvas.focus();
    } catch (error) {
      if (generation !== this.generation) return;
      this.busy = false;
      this.error = errorText(error);
      this.controls();
    }
  }
  key(event: KeyboardEvent) {
    if (!this.active || event.isComposing) return false;
    if (['Escape', 'Enter', 'Delete', 'Backspace'].includes(event.key)) {
      event.preventDefault();
      if (!event.repeat) {
        if (event.key === 'Escape' && !this.busy) this.owner.cancel();
        if (event.key === 'Enter') void this.commit();
      }
    }
    return true;
  }
  clear() {
    this.generation++;
    this.active = this.busy = false;
    this.row = null;
    this.error = '';
    this.owner.drawing.clearPreview();
    this.controls();
  }
}
