/** Workspace preferences and a document-origin SVG grid; never part of saved drawings. */
export interface DrawingGridPreferences {
  visible: boolean;
  snap: boolean;
  spacing: string;
  style: 'dots' | 'lines';
  majorIntensity: number;
  minorIntensity: number;
}
export interface EditorGridContext {
  id: string;
  label: string;
  spacing: string;
  snap: boolean;
}
export const sheetGridContext: EditorGridContext = {
  id: 'sheet',
  label: 'Drawing sheet',
  spacing: '5000',
  snap: true,
};
const preferences = new Map<string, DrawingGridPreferences>();
const listeners = new Set<() => void>();
let active: EditorGridContext = sheetGridContext;
export const activeGridContext = () => active;
export function activateGridContext(context: EditorGridContext) {
  active = context;
  for (const notify of listeners) notify();
}
const storageKey = (context: EditorGridContext) =>
  context.id === 'sheet' ? 'ecad.drawing-grid.v1' : `ecad.editor-grid.v1.${context.id}`;
export function validGridSpacing(value: string) {
  return /^\d+$/.test(value) && BigInt(value) > 0n && BigInt(value) <= 4294967295n;
}
// The midpoint reproduces the paper style's original grid colour.
function intensity(value: unknown) {
  return typeof value === 'number' && Number.isInteger(value) && value >= 0 && value <= 100
    ? value
    : 50;
}
export function drawingGrid(context: EditorGridContext = active): DrawingGridPreferences {
  let preference = preferences.get(context.id);
  if (!preference) {
    preference = {
      visible: true,
      snap: context.snap,
      spacing: context.spacing,
      style: 'dots',
      majorIntensity: 50,
      minorIntensity: 50,
    };
    try {
      const p = JSON.parse(localStorage.getItem(storageKey(context)) ?? 'null');
      if (
        p &&
        typeof p.visible === 'boolean' &&
        typeof p.snap === 'boolean' &&
        typeof p.spacing === 'string' &&
        validGridSpacing(p.spacing) &&
        ['dots', 'lines'].includes(p.style)
      )
        preference = {
          ...p,
          majorIntensity: intensity(p.majorIntensity),
          minorIntensity: intensity(p.minorIntensity),
        };
    } catch {
      /* Invalid or unavailable storage uses this editor's defaults. */
    }
    preferences.set(context.id, preference!);
  }
  return { ...preference! };
}
export const gridInput = (context: EditorGridContext = active) => {
  const p = drawingGrid(context);
  return { enabled: p.snap, spacing: p.spacing };
};
export function setDrawingGrid(next: DrawingGridPreferences, context: EditorGridContext = active) {
  if (!validGridSpacing(next.spacing))
    throw new Error('Enter grid spacing between 0.001 mm and 4294967.295 mm.');
  const preference = { ...next, spacing: BigInt(next.spacing).toString() };
  preferences.set(context.id, preference);
  try {
    localStorage.setItem(storageKey(context), JSON.stringify(preference));
  } catch {
    /* Session-only preferences remain usable. */
  }
  for (const notify of listeners) notify();
}
export function observeDrawingGrid(notify: () => void) {
  listeners.add(notify);
}
let serial = 0;
/** Repaint only the overlay, preserving live previews and hit targets. Dense grids thin by powers of five. */
export function paintDrawingGrid(
  svg: SVGSVGElement,
  bounds: Record<string, number> | null,
  context: EditorGridContext = sheetGridContext,
) {
  const preference = drawingGrid(context);
  svg.querySelector('[data-drawing-grid]')?.remove();
  if (!bounds || !preference.visible) return;
  const ns = 'http://www.w3.org/2000/svg';
  const make = (tag: string, attrs: Record<string, string | number>) => {
    const node = document.createElementNS(ns, tag);
    for (const [key, value] of Object.entries(attrs)) node.setAttribute(key, String(value));
    return node;
  };
  const matrix = svg.getScreenCTM();
  const scale = matrix ? Math.hypot(matrix.a, matrix.b) : 1;
  if (!(scale > 0)) return;
  let step = Number(preference.spacing) / 1000;
  while (step * scale < 7) step *= 5;
  const group = make('g', {
    'data-drawing-grid': '',
    'pointer-events': 'none',
    'aria-hidden': 'true',
  });
  const defs = make('defs', {});
  const id = `drawing-grid-${++serial}`;
  const pattern = make('pattern', {
    id,
    width: step * 5,
    height: step * 5,
    patternUnits: 'userSpaceOnUse',
    x: 0,
    y: 0,
    overflow: 'visible',
  });
  const dots = preference.style === 'dots';
  const gridColour = (level: 'major' | 'minor', fallback: string, strength: number) => {
    const base = `var(--paper-grid-${level}, ${fallback})`;
    if (strength === 50) return base;
    const toward = strength < 50 ? 'transparent' : 'var(--grid-strong-ink, black)';
    return `color-mix(in srgb, ${base}, ${toward} ${Math.abs(strength - 50) * 2}%)`;
  };
  const major = gridColour('major', dots ? '#8d9ea8' : '#a9bac4', preference.majorIntensity);
  const minor = gridColour('minor', dots ? '#bdc9d0' : '#d6dfe4', preference.minorIntensity);
  if (dots) {
    for (let x = 0; x < 5; x++)
      for (let y = 0; y < 5; y++)
        pattern.append(
          make('circle', {
            cx: x * step,
            cy: y * step,
            r: (x === 0 && y === 0 ? 1.1 : 0.65) / scale,
            fill: x === 0 && y === 0 ? major : minor,
          }),
        );
  } else {
    for (let i = 0; i < 5; i++) {
      pattern.append(
        make('path', {
          d: `M ${i * step} 0 V ${step * 5} M 0 ${i * step} H ${step * 5}`,
          fill: 'none',
          stroke: i === 0 ? major : minor,
          'stroke-width': (i === 0 ? 0.8 : 0.5) / scale,
        }),
      );
    }
  }
  defs.append(pattern);
  group.append(
    defs,
    make('rect', {
      ...bounds,
      fill: `url(#${id})`,
      'data-grid-spacing': preference.spacing,
      'data-grid-display-step': step * 1000,
    }),
  );
  const paper = svg.querySelector('.sheet-paper,[data-grid-background]');
  if (paper) paper.after(group);
  else svg.prepend(group);
}
