import { rememberShape, shapeRepeat } from '../../shared/controls/shape-repeat';
/** Two-point symbol artwork with optional dimensions from the captured first point. */
import { PrimitiveDimensions } from '../../shared/controls/primitive-dimensions';
import { element } from '../../shared/controls/ui';
import type { DimensionLocks } from '../../shared/controls/live-dimensions';
import { dimensionGridPoint, type GridCapture } from '../../shared/drawing/grid-pointer';
import { TwoPointTool } from '../../shared/tools/two-point-tool';

export type SymbolPoint = [string, string] & { grid?: GridCapture };
type Shape = 'line' | 'rectangle' | 'circle' | 'ellipse' | 'polygon';

export class SymbolShapeTool {
  private panel = element('div', 'placement-pane');
  private error = element('p', 'placement-error');
  private dimensions: PrimitiveDimensions;
  private gesture: TwoPointTool<SymbolPoint>;
  private repeat = shapeRepeat('symbol', () => this.owner.svg.parentElement?.focus());
  private latest: SymbolPoint | null = null;
  private finishing = false;
  private readonly hoverStart = (event: PointerEvent) => {
    if (!this.gesture.start) this.point(event);
  };

  constructor(
    private kind: Shape,
    private owner: {
      svg: SVGSVGElement;
      preview: (edit: object) => void;
      finish: () => Promise<boolean>;
      cancel: () => void;
      artworkSnap: { clear(): void };
    },
    private repeatShape: (sides: string) => Promise<void>,
    sides: string | undefined,
    private point: (event: PointerEvent, artwork?: boolean, raw?: boolean) => SymbolPoint | null,
  ) {
    const bar = element('div', 'move-bar moving symbol-dimension-bar');
    bar.setAttribute('role', 'group');
    bar.setAttribute('aria-label', 'Symbol shape dimensions');
    this.dimensions = new PrimitiveDimensions(
      () => void this.place(),
      owner.cancel,
      () => this.toggleEntry(),
    );
    if (sides) this.dimensions.polygonSides.value = sides;
    owner.svg.after(this.repeat.label);
    this.error.hidden = true;
    this.error.setAttribute('role', 'alert');
    this.dimensions.lineSnap.hidden = kind !== 'line';
    this.dimensions.polygonSides.hidden = kind !== 'polygon';
    this.dimensions.toggle.hidden = kind === 'line';
    bar.append(
      this.dimensions.polygonSides,
      this.dimensions.lineSnap,
      this.dimensions.toggle,
      this.dimensions.root,
      this.error,
    );
    this.panel.append(bar);
    this.panel.hidden = true;
    owner.svg.after(this.panel);
    this.gesture = new TwoPointTool(owner.svg, {
      polygonSides: kind === 'polygon' ? this.dimensions.polygonSides : undefined,
      dimensionShape: kind !== 'ellipse' ? kind : undefined,
      dimensionPoint:
        kind !== 'ellipse' ? (p) => dimensionGridPoint(p[0], p[1], p.grid) : undefined,
      point: (event) => {
        if (!this.dimensions.root.hidden) return null;
        const construction = !!(
          this.gesture.start &&
          this.kind === 'line' &&
          this.dimensions.lineSnap.value
        );
        if (construction) this.owner.artworkSnap.clear();
        return this.point(event, true, construction);
      },
      phase: () => {
        this.panel.hidden = kind === 'polygon' || kind === 'circle' || kind === 'rectangle';
      },
      preview: (a, b, offsets) => {
        if (!this.dimensions.root.hidden || this.finishing) return;
        this.latest = b;
        this.preview(a, b, false, offsets);
      },
      finish: () => (this.dimensions.root.hidden ? this.finish() : Promise.resolve(true)),
      cancel: owner.cancel,
    });
    owner.svg.addEventListener('pointermove', this.hoverStart);
  }
  private preview(start: SymbolPoint, end: SymbolPoint, exact: boolean, offsets?: DimensionLocks) {
    // Translate the typed endpoint by the same snap displacement as the start.
    this.owner.preview({
      kind:
        this.kind === 'polygon' || this.kind === 'circle' || this.kind === 'ellipse'
          ? this.kind
          : 'primitive',
      ...(this.kind === 'line' || this.kind === 'rectangle' ? { primitive: this.kind } : {}),
      ...(this.kind === 'polygon' ? { sides: Number(this.dimensions.polygonSides.value) } : {}),
      start,
      end,
      ...(!exact &&
      this.kind === 'line' &&
      this.dimensions.lineSnap.value &&
      end.grid &&
      !end.grid.suppressed
        ? {
            line_snap: {
              mode: this.dimensions.lineSnap.value,
              tolerance_um: end.grid.tolerance_um,
            },
          }
        : {}),
      ...(offsets
        ? {
            [this.kind === 'line' || this.kind === 'polygon' ? 'line_dimensions' : 'axis_offsets']:
              offsets,
          }
        : {}),
      pointer_grid: [
        ...(start.grid
          ? [{ field: 'start', capture: start.grid, ...(exact ? { translate: ['end'] } : {}) }]
          : []),
        ...(end.grid ? [{ field: 'end', capture: end.grid }] : []),
      ],
    });
  }
  showDimensions(start: SymbolPoint, end: SymbolPoint) {
    this.gesture.showDimensions(start, end);
  }
  private toggleEntry() {
    const start = this.gesture.start;
    if (!start || this.finishing) return;
    this.error.hidden = true;
    this.dimensions.lineSnap.hidden = this.kind !== 'line' || this.dimensions.root.hidden;
    if (this.dimensions.root.hidden) {
      this.owner.artworkSnap.clear();
      this.dimensions.open(this.kind, start, this.latest ?? start);
    } else {
      this.dimensions.close();
      this.owner.svg.parentElement?.focus();
    }
  }
  private async finish() {
    const repeat = this.repeat.input.checked;
    const placed = await this.owner.finish();
    if (placed) rememberShape('symbol', this.kind);
    if (placed && repeat) await this.repeatShape(this.dimensions.polygonSides.value);
    return placed;
  }
  private async place() {
    const start = this.gesture.start;
    if (!start || this.finishing) return;
    try {
      const end = this.dimensions.endpoint(start);
      this.finishing = this.panel.inert = true;
      this.preview(start, end, true);
      if (!(await this.finish())) throw new Error('Check the dimensions and try again.');
    } catch (error) {
      this.error.textContent = error instanceof Error ? error.message : String(error);
      this.error.hidden = false;
    } finally {
      this.finishing = this.panel.inert = false;
    }
  }
  key(event: KeyboardEvent) {
    if (
      this.kind === 'line' ||
      event.key !== 'Tab' ||
      event.repeat ||
      event.shiftKey ||
      event.isComposing ||
      this.panel.hidden ||
      !this.dimensions.root.hidden
    )
      return false;
    event.preventDefault();
    event.stopPropagation();
    this.toggleEntry();
    return true;
  }
  close() {
    this.owner.svg.removeEventListener('pointermove', this.hoverStart);
    this.gesture.close();
    this.panel.remove();
    this.repeat.label.remove();
  }
}
