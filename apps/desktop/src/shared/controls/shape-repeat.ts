type Workspace = 'sheet' | 'symbol' | 'template';
type Shape = 'rectangle' | 'line' | 'ellipse' | 'circle' | 'polygon';

// Only the tool name survives placement. The next invocation captures fresh geometry and context.
const lastShape = new Map<Workspace, Shape>();

export function rememberShape(workspace: Workspace, shape: Shape) {
  lastShape.set(workspace, shape);
}

export function lastShapeAction(workspace: Workspace) {
  const shape = lastShape.get(workspace);
  if (!shape) return null;
  return workspace === 'sheet' ? `drawing.${shape}.create` : `${workspace}.draw.${shape}`;
}
