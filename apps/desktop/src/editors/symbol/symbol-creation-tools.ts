/** Definition adapters over shared point/two-point gestures and path keys; Rust owns closed edits. */
import type { SymbolArtworkSnap } from './symbol-artwork-snap';
import { SymbolShapeTool, type SymbolPoint as Point } from './symbol-shape-tool';
import { PointPlacementTool } from '../../shared/tools/point-placement-tool';
import { pathCommand } from '../../shared/tools/path-keys';
import { editorGridPoint, type GridCapture } from '../../shared/drawing/grid-pointer';
import { symbolGridContext } from './symbol-geometry';
import { element } from '../../shared/controls/ui';
import { TextContentEditor } from '../../shared/text/text-content';
import type { SymbolEditorRow } from '../../bridge/types';
import { dimension, readDimension } from '../../shared/controls/dimensions';
export class SymbolCreationTools {
  private gesture: { close: () => void } | null = null;
  private path: Point[] | null = null;
  private finishPath: (() => Promise<void>) | null = null;
  get active() {
    return this.gesture !== null;
  }
  constructor(
    private owner: {
      svg: SVGSVGElement;
      artworkSnap: SymbolArtworkSnap;
      pinGrid: (suppressed: boolean) => GridCapture | undefined;
      model: () => SymbolEditorRow | null;
      prepare: () => Promise<boolean>;
      begin: () => void;
      preview: (edit: object) => void;
      finish: () => Promise<boolean>;
      arm: (kind: string, message: string) => Promise<void>;
      cancel: () => void;
      error: (e: unknown) => void;
    },
  ) {}
  showLineDimensions(start: Point, end: Point) {
    if (this.gesture instanceof SymbolShapeTool) this.gesture.showDimensions(start, end);
  }
  clear() {
    this.gesture?.close();
    this.gesture = null;
    this.path = null;
    this.finishPath = null;
  }
  private point = (event: PointerEvent, artwork = true, raw = false): Point | null => {
    const p = editorGridPoint(this.owner.svg, event, symbolGridContext, artwork);
    if (!p) return null;
    const point: Point = [String(p.x), String(p.y)];
    point.grid = p.grid;
    return artwork && !raw ? this.owner.artworkSnap.resolve(point, this.owner.model()) : point;
  };
  async pins() {
    if (!(await this.owner.prepare())) return;
    this.owner.begin();
    const labels = new Set(this.owner.model()!.pins.map((p) => p.label));
    let n = 1;
    while (labels.has(String(n))) n++;
    this.gesture = new PointPlacementTool(this.owner.svg, {
      point: (event) => {
        const p = this.point(event, false);
        if (p) p.grid = this.owner.pinGrid(event.altKey) ?? p.grid;
        return p;
      },
      preview: (p) =>
        this.owner.preview({
          kind: 'add_pin',
          label: String(n),
          position: p,
          pointer_grid: p.grid ? [{ field: 'position', capture: p.grid }] : [],
        }),
      place: async () => {
        if (await this.owner.finish()) await this.pins();
      },
      cancel: this.owner.cancel,
      error: this.owner.error,
    });
    await this.owner.arm('pin', 'Place local pins · click to place · Escape finishes');
  }
  async draw(
    kind: 'line' | 'rectangle' | 'circle' | 'ellipse' | 'polygon' | 'path' | 'text',
    sides?: string,
  ) {
    if (!(await this.owner.prepare())) return;
    this.owner.begin();
    if (kind === 'path') {
      await this.startPath();
      return;
    }
    if (kind === 'text') {
      await this.text();
      return;
    }
    const draft = this.owner.model()!;
    this.gesture = new SymbolShapeTool(
      kind,
      this.owner,
      async (count) => {
        const current = this.owner.model();
        if (
          !this.active &&
          current?.definition === draft.definition &&
          current.revision.epoch === draft.revision.epoch
        )
          await this.draw(kind, count);
      },
      sides,
      this.point,
    );
    await this.owner.arm(
      kind,
      kind === 'polygon'
        ? 'Polygon · choose centre, then first vertex or type radius · Tab for angle'
        : kind === 'circle'
          ? 'Circle · choose centre, then rim or type a radius · Tab for diameter'
          : `Draw ${kind} · click twice or drag · Tab for dimensions after first click · Escape cancels`,
    );
  }
  private async startPath() {
    this.path = [];
    const edit = (points: Point[]) => ({
      kind: 'new_path',
      points,
      pointer_grid: points.flatMap((p, index) =>
        p.grid ? [{ field: 'points', index, capture: p.grid }] : [],
      ),
    });
    this.gesture = new PointPlacementTool(this.owner.svg, {
      point: this.point,
      preview: (p) => {
        if (this.path?.length && this.path.at(-1)!.some((v, i) => v !== p[i]))
          this.owner.preview(edit([...this.path, p]));
      },
      place: async (p) => {
        if (!this.path || this.path.length >= 4096) return;
        if (!this.path.length || this.path.at(-1)!.some((v, i) => v !== p[i])) this.path.push(p);
      },
      cancel: this.owner.cancel,
      error: this.owner.error,
    });
    this.finishPath = async () => {
      if (!this.path || this.path.length < 2) return;
      this.owner.preview(edit(this.path));
      await this.owner.finish();
    };
    await this.owner.arm(
      'path',
      'Path · click vertices · Enter finishes · Backspace removes last · Escape cancels',
    );
  }
  key(event: KeyboardEvent) {
    if (this.gesture instanceof SymbolShapeTool) return this.gesture.key(event);
    if (!this.path) return false;
    const command = pathCommand(event);
    if (!command) return false;
    event.stopPropagation();
    if (command === 'cancel') this.owner.cancel();
    else if (command === 'back') this.path.pop();
    else void this.finishPath?.().catch(this.owner.error);
    return true;
  }
  private async text() {
    const dialog = element('dialog', 'settings-dialog');
    dialog.setAttribute('aria-label', 'Insert symbol text');
    const input = new TextContentEditor([{ kind: 'literal', value: '' }], () => {}, {
      literal: true,
      label: 'New symbol text',
      rows: 4,
      className: 'property-input',
    }).textarea;
    const error = element('p', 'settings-error'),
      ok = element('button', 'plain', 'Place text'),
      cancel = element('button', 'plain', 'Cancel');
    dialog.append(element('strong', '', 'Literal symbol text'), input, error, cancel, ok);
    document.body.append(dialog);
    this.gesture = {
      close: () => {
        dialog.close();
        dialog.remove();
      },
    };
    dialog.addEventListener('cancel', (e) => {
      e.preventDefault();
      this.owner.cancel();
    });
    cancel.addEventListener('click', this.owner.cancel);
    ok.addEventListener('click', () => {
      const content = input.value;
      if (!content.trim()) {
        error.textContent = 'Enter text to place';
        return;
      }
      dialog.close();
      dialog.remove();
      this.gesture = new PointPlacementTool(this.owner.svg, {
        point: this.point,
        preview: (p) =>
          this.owner.preview({
            kind: 'text',
            content,
            position: p,
            pointer_grid: p.grid ? [{ field: 'position', capture: p.grid }] : [],
          }),
        place: async () => {
          await this.owner.finish();
        },
        cancel: this.owner.cancel,
        error: this.owner.error,
      });
      void this.owner.arm('text', 'Place symbol text · click anchor · Escape cancels');
    });
    await this.owner.arm('text', 'Enter literal text, then place its anchor');
    dialog.showModal();
    input.focus();
  }
  async arrange() {
    if (!(await this.owner.prepare())) return;
    this.owner.begin();
    const dialog = element('dialog', 'settings-dialog');
    dialog.setAttribute('aria-label', 'Arrange symbol selection');
    const operation = element('select', 'property-input');
    operation.setAttribute('aria-label', 'Symbol arrangement');
    for (const [value, label] of [
      ['move', 'Move by offset'],
      ['rotate', 'Rotate 90° about pivot'],
      ['mirror_x', 'Mirror about vertical pivot'],
      ['mirror_y', 'Mirror about horizontal pivot'],
      ['align_x', 'Align origin X'],
      ['align_y', 'Align origin Y'],
      ['distribute_x', 'Distribute origins X'],
      ['distribute_y', 'Distribute origins Y'],
    ]) {
      const o = element('option', '', label);
      o.value = value;
      operation.append(o);
    }
    const x = element('input', 'property-input'),
      y = element('input', 'property-input');
    x.value = y.value = '0';
    dimension(x, 'Arrangement X (µm)');
    dimension(y, 'Arrangement Y (µm)');
    const note = element(
      'p',
      'settings-note',
      'Move uses offsets; rotate/mirror use an explicit pivot; align uses X or Y. Distribution preserves extrema and needs three objects.',
    );
    const error = element('p', 'settings-error'),
      apply = element('button', 'plain', 'Apply arrangement'),
      cancel = element('button', 'plain', 'Cancel');
    dialog.append(operation, x, y, note, error, cancel, apply);
    document.body.append(dialog);
    this.gesture = {
      close: () => {
        dialog.close();
        dialog.remove();
      },
    };
    dialog.addEventListener('cancel', (e) => {
      e.preventDefault();
      this.owner.cancel();
    });
    cancel.addEventListener('click', this.owner.cancel);
    apply.addEventListener('click', () => {
      try {
        this.owner.preview({
          kind: 'arrange',
          operation: operation.value,
          values: [readDimension(x), readDimension(y)],
        });
        void this.owner.finish().catch((e) => {
          error.textContent = String(e);
        });
      } catch (e) {
        error.textContent = String(e);
      }
    });
    await this.owner.arm('arrange', 'Arrange selected local origins');
    dialog.showModal();
    operation.focus();
  }
}
