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
  },
  target: Target,
  point: PointerPosition,
): Promise<DragPlacement | null> {
  if (owner.blocked()) return null;
  if (Object.keys(owner.context().cable_segments ?? {}).length) {
    return owner.tools().routeSegment.beginDrag(owner.context(), {
      ...point,
      routeReference: `${target.kind}:${target.id}`,
      routeVertex: undefined,
    });
  }
  if (target.kind === 'route' && Object.keys(owner.context().route_segments ?? {}).length) {
    return owner.tools().routeSegment.beginDrag(owner.context(), {
      ...point,
      routeReference: target.id,
      routeVertex: undefined,
    });
  }
  if (target.kind === 'cable' && owner.targets().length === 1)
    return owner.tools().routeSegment.beginDrag(owner.context(), point);
  if (target.kind === 'route' && owner.targets().length === 1) {
    if (point.routeEnd)
      return owner.tools().wire.beginContinuation(owner.context(), target, point.routeEnd, point);
    return owner.tools().routeSegment.beginDrag(owner.context(), point);
  }
  return owner.tools().movement.beginDrag(owner.context(), target, point);
}
