/** Sheet gesture dispatch keeps free-end continuation separate from layout and section movement. */
import type { Context, Target } from '../../bridge/types';
import type { DragPlacement, PointerPosition } from '../../canvas-input';
import type { SheetTools } from './sheet-tools';
export async function beginSheetDrag(
  owner: {
    blocked: () => boolean;
    targets: () => Target[];
    context: () => Context;
    tools: () => SheetTools;
    status: (message: string, error?: boolean) => void;
  },
  target: Target,
  point: PointerPosition,
): Promise<DragPlacement | null> {
  if (owner.blocked()) return null;
  if (target.kind === 'route' && owner.targets().length === 1) {
    if (point.routeEnd)
      return owner.tools().wire.beginContinuation(owner.context(), target, point.routeEnd, point);
    return owner.tools().routeSegment.beginDrag(owner.context(), point);
  }
  if (
    owner
      .targets()
      .some((t) => !['anchor', 'label', 'polyline', 'picture', 'symbol'].includes(t.kind))
  ) {
    owner.status(
      'Drag terminal anchors to move connected routes. Labels and graphical paths can be dragged directly.',
      true,
    );
    return null;
  }
  return owner.tools().movement.beginDrag(owner.context(), target, point);
}
