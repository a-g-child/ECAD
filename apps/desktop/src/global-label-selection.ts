/** Selection and revision-bound inspection for placed sheet net labels. */
import { inputId, send } from './bridge/transport';
import type { Context, Reply, Snapshot } from './bridge/types';
import type { DrawingCanvas } from './canvas';
import { inspectGlobalLabel } from './global-label-properties';
import { placeNetLabel, type NetAttachment, type PlacedNetLabel } from './net-label-placement';
import type { Shell } from './workspace/shell';

export class GlobalLabelSelection {
  private selectedLabel: { id: string; sheet: string; epoch: string } | null = null;
  private inspectorRevision = '';
  constructor(
    private shell: Shell,
    private drawing: DrawingCanvas,
    private owner: {
      snapshot: () => Snapshot | null;
      context: () => Context;
      sheet: () => string;
      view: () => string | null;
      clearObjectSelection: () => void;
      apply: (reply: Reply) => Promise<void>;
    },
  ) {}
  clear() {
    this.selectedLabel = null;
    this.inspectorRevision = '';
    this.drawing.selectNetLabel(null);
  }
  render(rename = false) {
    if (!this.selectedLabel) return false;
    const snapshot = this.owner.snapshot();
    const label = snapshot?.global_labels.find(
      (item) => item.id === this.selectedLabel?.id && item.view === this.owner.view(),
    );
    if (
      !snapshot ||
      !label ||
      this.selectedLabel?.sheet !== this.owner.sheet() ||
      this.selectedLabel.epoch !== snapshot.revision.epoch ||
      snapshot.template_editor ||
      snapshot.symbol_editor
    ) {
      this.clear();
      return false;
    }
    this.drawing.selectNetLabel(label.id);
    this.shell.surfaces.status('sheet', { selection: '1 selected' });
    const key = JSON.stringify([label.id, snapshot.revision]);
    let field = this.shell.inspector.querySelector<HTMLInputElement>(
      '.global-label-properties input',
    );
    if (!field || this.inspectorRevision !== key) {
      const captured = { ...this.owner.context(), focus: 'workspace', selection: [] };
      field = inspectGlobalLabel(this.shell, snapshot, label, async (name, attachment) => {
        await this.owner.apply(
          await send({
            type: 'edit_global_label',
            context: captured,
            input: inputId(),
            id: label.id,
            name,
            attachment,
          }),
        );
      });
      this.inspectorRevision = key;
    }
    if (rename) {
      field.focus();
      field.select();
    }
    return true;
  }
  select(label: PlacedNetLabel, drop?: PointerEvent, rename = false) {
    const snapshot = this.owner.snapshot();
    if (!snapshot || this.owner.view() !== label.view) return;
    if (drop) {
      const captured = { ...this.owner.context(), focus: 'workspace', selection: [] };
      placeNetLabel(
        this.shell.svg,
        snapshot,
        label.view,
        label.net,
        async (attachment: NetAttachment) => {
          await this.owner.apply(
            await send({
              type: 'edit_global_label',
              input: inputId(),
              context: captured,
              id: label.id,
              net: label.net,
              attachment,
            }),
          );
        },
        drop,
      );
      return;
    }
    this.owner.clearObjectSelection();
    this.selectedLabel = {
      id: label.id,
      sheet: this.owner.sheet(),
      epoch: snapshot.revision.epoch,
    };
    this.shell.panes.show('properties');
    this.render(rename);
  }
}
