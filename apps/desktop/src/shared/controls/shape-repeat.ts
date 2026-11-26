import { element } from './ui';

/** Each drafting workspace remembers its own two-point placement preference. */
export function shapeRepeat(workspace: 'sheet' | 'symbol' | 'template', focus: () => void) {
  const key = 'ecad.' + workspace + '.repeat-shape-placement';
  const label = element('label', 'shape-repeat');
  const input = element('input');
  input.type = 'checkbox';
  input.checked = localStorage.getItem(key) === 'true';
  input.addEventListener('change', () => {
    localStorage.setItem(key, String(input.checked));
    focus();
  });
  label.append(input, 'Keep placing');
  return { label, input };
}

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
