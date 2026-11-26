import type { SceneRow } from '../../bridge/types';
import type { DragPlacement, PointerPosition } from '../../canvas-input';
import { gridInput, sheetGridContext } from '../../shared/drawing/grid';
import {
  resizeRectangle,
  resizeEllipse,
  snapArtworkPoint,
  type ExactPoint,
  type Grip,
} from '../../shared/drawing/rectangle';

export function artworkDrag(
  row: SceneRow,
  start: PointerPosition,
  original: ExactPoint[],
  grip: Grip | number,
  preview: (row: SceneRow) => void,
  clear: () => void,
  commit: (points: ExactPoint[]) => Promise<void>,
): DragPlacement {
  const grid = gridInput(sheetGridContext);
  const proposal = (p: PointerPosition) => {
    const capture = {
      grid,
      tolerance_um: p.tolerance,
      suppressed: !!p.suppressed,
    };
    if (row.shape === 'ellipse' && typeof grip !== 'number') {
      const { a, b } = resizeEllipse(
        original[0],
        original[1],
        grip,
        [start.x, start.y],
        [p.x, p.y],
        capture,
      );
      return [a, b];
    }
    if (typeof grip !== 'number')
      return resizeRectangle(original, grip, [start.x, start.y], [p.x, p.y], capture);
    const [x, y] = original[grip];
    const [u, v] = snapArtworkPoint(
      BigInt(x) + BigInt(p.x) - BigInt(start.x),
      BigInt(y) + BigInt(p.y) - BigInt(start.y),
      capture,
    );
    const last = original.length - 1;
    const closed = original[0].every((value, axis) => value === original[last][axis]);
    return original.map((point, i): ExactPoint =>
      i === grip || (closed && grip === 0 && i === last) ? [String(u), String(v)] : point,
    );
  };
  return {
    point(p) {
      const vertices = proposal(p);
      preview({
        ...row,
        rectangle_vertices: typeof grip === 'number' ? undefined : vertices,
        points: vertices.map(([x, y]) => [Number(x) / 1000, Number(y) / 1000]),
      });
    },
    async finish(p) {
      const vertices = proposal(p);
      clear();
      if (vertices.some(([x, y], i) => x !== original[i][0] || y !== original[i][1]))
        await commit(vertices);
    },
    cancel: clear,
  };
}
