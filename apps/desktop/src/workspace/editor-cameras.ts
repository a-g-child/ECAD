/** Camera identity/compatibility belongs to concrete editor coordinate systems, not electrical data. */
import type { Snapshot } from '../bridge/types';
import type { DrawingCanvas } from '../canvas';
import type { SheetWorkspace } from '../editors/sheet/sheet-workspace';
import type { TemplateEditor } from '../editors/template/template-editor';
import type { SymbolEditor } from '../editors/symbol/symbol-editor';
import { validCamera } from './camera-views-store';
export interface CameraFrame {
  scope: string;
  compatibility: string;
  label: string;
  box: number[];
  stamp: string;
}
export class EditorCameras {
  constructor(
    private owner: {
      drawing: DrawingCanvas;
      paper: SheetWorkspace;
      template: TemplateEditor;
      symbol: SymbolEditor;
    },
  ) {}
  capture(snapshot: Snapshot): CameraFrame | null {
    if (!snapshot.project_id) return null;
    const project = [snapshot.project_id, snapshot.path ?? `session:${snapshot.project_handle}`];
    let scope: unknown[], compatibility: unknown, box: number[], label: string;
    if (snapshot.symbol_editor) {
      const s = snapshot.symbol_editor;
      scope = [...project, 'symbol', s.definition];
      compatibility = 'symbol-local-mm-v1';
      box = this.owner.symbol.camera();
      label = `Symbol · ${s.name}`;
    } else if (snapshot.template_editor) {
      const t = snapshot.template_editor,
        variant = t.variants.find((v) => v.id === t.selected);
      if (!variant) return null;
      scope = [...project, 'template', t.definition, variant.id];
      compatibility = variant.paper;
      box = this.owner.template.camera();
      label = `Template · ${variant.name}`;
    } else {
      const s = this.owner.paper.sheet;
      if (!s) return null;
      scope = [...project, 'sheet', s.id];
      compatibility = [
        s.width,
        s.height,
        s.view,
        s.paper_x,
        s.paper_y,
        s.source_x,
        s.source_y,
        s.numerator,
        s.denominator,
      ];
      box = this.owner.drawing.camera();
      label = `${s.number} · ${s.title}`;
    }
    if (!validCamera(box)) return null;
    return {
      scope: JSON.stringify(scope),
      compatibility: JSON.stringify(compatibility),
      box,
      label,
      stamp: JSON.stringify([
        snapshot.project_handle,
        snapshot.revision,
        snapshot.template_editor?.revision,
        snapshot.symbol_editor?.revision,
        scope,
        compatibility,
      ]),
    };
  }
  restore(snapshot: Snapshot, box: number[]) {
    if (!validCamera(box)) throw new Error('This camera is invalid.');
    if (snapshot.symbol_editor) this.owner.symbol.restoreCamera(box);
    else if (snapshot.template_editor) this.owner.template.restoreCamera(box);
    else this.owner.drawing.restoreCamera(box);
  }
}
