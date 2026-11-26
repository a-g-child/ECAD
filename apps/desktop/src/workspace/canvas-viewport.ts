/** Visible work area within a canvas extending beneath anchored workspace overlays. */
export interface ViewportRect {
  x: number;
  y: number;
  width: number;
  height: number;
}
/** Fit world bounds into a pixel-space safe rectangle, retaining the full canvas aspect. */
export function fitCanvasBox(world: number[], canvas: ViewportRect, safe: ViewportRect): number[] {
  if (canvas.width <= 0 || canvas.height <= 0 || safe.width <= 0 || safe.height <= 0)
    return [...world];
  const scale = Math.min(safe.width / Math.max(1, world[2]), safe.height / Math.max(1, world[3]));
  return [
    world[0] + world[2] / 2 - (safe.x + safe.width / 2) / scale,
    world[1] + world[3] / 2 - (safe.y + safe.height / 2) / scale,
    canvas.width / scale,
    canvas.height / scale,
  ];
}
/** Canvas-local bounds for tools and explicit Fit; non-workspace previews keep their full area. */
export function visibleCanvasRect(canvas: Element): ViewportRect {
  const bounds = canvas.getBoundingClientRect();
  const workspace = canvas.closest<HTMLElement>('.workspace');
  if (!workspace) return { x: 0, y: 0, width: bounds.width, height: bounds.height };
  const style = getComputedStyle(workspace);
  // Resolve calc()/inherited layout tokens through the actual mounted overlay bounds.
  const left = workspace.querySelector('.project-pane')?.getBoundingClientRect();
  const right = workspace.querySelector('.inspector-pane')?.getBoundingClientRect();
  const ribbon = document.querySelector('.ribbon')?.getBoundingClientRect();
  const tabs = workspace.querySelector('.drawing-tabs')?.getBoundingClientRect();
  const gap = parseFloat(style.getPropertyValue('--workbench-gap')) || 8;
  const x = Math.max(0, (left?.right ?? bounds.left) + gap - bounds.left);
  const y = Math.max(0, (ribbon?.bottom ?? bounds.top) + gap - bounds.top);
  const endX = Math.min(bounds.width, (right?.left ?? bounds.right) - gap - bounds.left);
  const endY = Math.min(bounds.height, (tabs?.top ?? bounds.bottom) - gap - bounds.top);
  return { x, y, width: Math.max(1, endX - x), height: Math.max(1, endY - y) };
}
export function fitWorkspaceBox(svg: SVGSVGElement, world: number[]) {
  if (!svg.closest('.workspace')) return world;
  const canvas = svg.getBoundingClientRect();
  return fitCanvasBox(world, canvas, visibleCanvasRect(svg));
}
