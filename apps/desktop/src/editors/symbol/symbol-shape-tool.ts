import { rememberShape } from '../../shared/controls/shape-repeat';
/** Two-point symbol artwork with optional dimensions from the captured first point. */
import { polygonSidesControl, lineSnapControl } from '../../shared/controls/primitive-dimensions';
import type { DimensionLocks } from '../../shared/controls/live-dimensions';
import { dimensionGridPoint, type GridCapture } from '../../shared/drawing/grid-pointer';
import { TwoPointTool } from '../../shared/tools/two-point-tool';

export type SymbolPoint = [string, string] & { grid?: GridCapture };
type Shape = 'line' | 'rectangle' | 'circle' | 'ellipse' | 'polygon';

export class SymbolShapeTool {
  private lineSnap = lineSnapControl();
  private polygonSides = polygonSidesControl();
  private gesture: TwoPointTool<SymbolPoint>;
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
    if (sides) this.polygonSides.value = sides;
    this.gesture = new TwoPointTool(owner.svg, {
      parameter:
        kind === 'polygon' ? this.polygonSides : kind === 'line' ? this.lineSnap : undefined,
      dimensionShape: kind,
      dimensionPoint: (p) => dimensionGridPoint(p[0], p[1], p.grid),
      point: (event) => {
        const construction = !!(this.gesture.start && this.kind === 'line' && this.lineSnap.value);
        if (construction) this.owner.artworkSnap.clear();
        return this.point(event, true, construction);
      },
      preview: (a, b, offsets) => this.preview(a, b, offsets),
      finish: () => this.finish(),
      cancel: owner.cancel,
    });
    owner.svg.addEventListener('pointermove', this.hoverStart);
  }
  private preview(start: SymbolPoint, end: SymbolPoint, offsets?: DimensionLocks) {
    // Translate the typed endpoint by the same snap displacement as the start.
    this.owner.preview({
      kind:
        this.kind === 'polygon' || this.kind === 'circle' || this.kind === 'ellipse'
          ? this.kind
          : 'primitive',
      ...(this.kind === 'line' || this.kind === 'rectangle' ? { primitive: this.kind } : {}),
      ...(this.kind === 'polygon' ? { sides: Number(this.polygonSides.value) } : {}),
      start,
      end,
      ...(this.kind === 'line' && this.lineSnap.value && end.grid && !end.grid.suppressed
        ? {
            line_snap: {
              mode: this.lineSnap.value,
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
        ...(start.grid ? [{ field: 'start', capture: start.grid }] : []),
        ...(end.grid ? [{ field: 'end', capture: end.grid }] : []),
      ],
    });
  }
  showDimensions(start: SymbolPoint, end: SymbolPoint) {
    this.gesture.showDimensions(start, end);
  }
  private async finish() {
    const placed = await this.owner.finish();
    if (placed) rememberShape('symbol', this.kind);
    if (placed) await this.repeatShape(this.polygonSides.value);
    return placed;
  }
  close() {
    this.owner.svg.removeEventListener('pointermove', this.hoverStart);
    this.gesture.close();
  }
}
