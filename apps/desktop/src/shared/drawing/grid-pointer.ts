/** Editor-local pointer intent resolved by the same headless grid arithmetic as sheet snapping. */
import { gridInput, type EditorGridContext } from './grid';
export interface GridCapture {
  grid: ReturnType<typeof gridInput>;
  tolerance_um: number;
  suppressed: boolean;
}
export interface EditorPointer {
  x: number;
  y: number;
  grid?: GridCapture;
}
export interface GridEditPoint {
  field: 'start' | 'end' | 'position' | 'points';
  index?: number;
  capture: GridCapture;
  /** Translate a whole path or other point fields by one snapped reference offset. */
  translate?: true | ('start' | 'end')[];
}
export function editorGridPoint(
  svg: SVGSVGElement,
  event: PointerEvent,
  context: EditorGridContext,
  captureWithoutGrid = false,
): EditorPointer | null {
  const matrix = svg.getScreenCTM();
  if (!matrix) return null;
  const p = new DOMPoint(event.clientX, event.clientY).matrixTransform(matrix.inverse());
  const x = Math.round(p.x * 1000),
    y = Math.round(p.y * 1000);
  if (!Number.isSafeInteger(x) || !Number.isSafeInteger(y)) return null;
  const grid = gridInput(context);
  return {
    x,
    y,
    grid:
      grid.enabled || captureWithoutGrid
        ? {
            grid,
            tolerance_um: Math.min(4294967295, Math.round(8000 / Math.hypot(matrix.a, matrix.b))),
            suppressed: event.altKey,
          }
        : undefined,
  };
}

/** Display estimate for dimension fields while the authoritative grid preview is in flight. */
export function dimensionGridPoint(x: string, y: string, capture?: GridCapture): [string, string] {
  if (!capture?.grid.enabled || capture.suppressed) return [x, y];
  const spacing = Number(capture.grid.spacing);
  const nearest = (axis: string) => -Math.round(-Number(axis) / spacing) * spacing;
  const a = nearest(x),
    b = nearest(y);
  return Math.hypot(a - Number(x), b - Number(y)) <= capture.tolerance_um
    ? [String(a), String(b)]
    : [x, y];
}
