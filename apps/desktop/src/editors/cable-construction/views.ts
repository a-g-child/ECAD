import { type Part } from './model';
const ns = 'http://www.w3.org/2000/svg';
function shape(tag: string, attrs: Record<string, string | number> = {}) {
  const el = document.createElementNS(ns, tag);
  for (const [k, v] of Object.entries(attrs)) el.setAttribute(k, String(v));
  return el;
}
const colours: Record<string, string> = {
  jacket: '#454b50',
  screen: '#a0abb2',
  insulation: '#788da0',
  dielectric: '#e7dfc6',
  pair: '#424c54',
  group: '#424c54',
  drain: '#b88960',
  armour: '#74828a',
  separator: '#898373',
  filler: '#927d67',
  core: '#8b9196',
  conductor: '#c99664',
  fibre: '#73b8d0',
};
export function graphic(
  nodes: Part[],
  selected: Set<string>,
  side: boolean,
  select: (id: string, extend: boolean) => void,
) {
  const svg = shape('svg', {
    viewBox: side ? '0 0 560 240' : '0 0 360 260',
    role: 'group',
    'aria-label': side ? 'Longitudinal cutaway' : 'Cross-section',
  });
  const prefix = 'c' + crypto.randomUUID();
  const defs = shape('defs');
  svg.append(defs);
  function draw(n: Part, x: number, y: number, w: number, h: number, depth: number) {
    const children = nodes.filter((c) => c.parent === n.id);
    const g = shape('g', {
      role: 'button',
      tabindex: 0,
      'aria-label': n.name,
      'aria-pressed': String(selected.has(n.id)),
    });
    const title = shape('title');
    title.textContent = n.name;
    g.append(title);
    g.addEventListener('click', (e) => {
      e.stopPropagation();
      select(n.id, (e as MouseEvent).shiftKey);
    });
    g.addEventListener('keydown', (e) => {
      const key = e as KeyboardEvent;
      if (key.key === 'Enter' || key.key === ' ') {
        key.preventDefault();
        key.stopPropagation();
        select(n.id, key.shiftKey);
      }
    });
    svg.append(g);
    const p = n.physical,
      shades = n.kind === 'core' || n.kind === 'fibre' ? p.colours : [n.fields.colour];
    const shade = (c: string | undefined, fallback: string) =>
      c && CSS.supports('color', c) ? c : fallback;
    let fill = shade(shades[0], colours[n.kind]);
    if (shades[1]) {
      const id = prefix + n.id,
        pattern = shape('pattern', {
          id,
          width: 10,
          height: 10,
          patternUnits: 'userSpaceOnUse',
          patternTransform: 'rotate(20)',
        });
      pattern.append(
        shape('rect', { width: 10, height: 10, fill }),
        shape('rect', { width: 3, height: 10, fill: shade(shades[1], 'grey') }),
      );
      if (shades[2])
        pattern.append(
          shape('rect', { x: 5, width: 2, height: 10, fill: shade(shades[2], 'silver') }),
        );
      defs.append(pattern);
      fill = 'url(#' + id + ')';
    }
    if (side && n.kind === 'screen') {
      const id = prefix + n.id,
        pat = shape('pattern', { id, width: 12, height: 12, patternUnits: 'userSpaceOnUse' });
      pat.append(shape('rect', { width: 12, height: 12, fill }));
      if (n.fields.screen_type !== 'Foil')
        pat.append(
          shape('path', { d: 'M0 0 L12 12 M12 0 L0 12', stroke: '#53606a', 'stroke-width': 1.5 }),
        );
      defs.append(pat);
      fill = 'url(#' + id + ')';
    }
    const stroke = selected.has(n.id) ? 'var(--accent)' : 'var(--muted)';
    const flat = n.fields.profile === 'Flat' || n.fields.profile === 'Ribbon';
    const rect = side || flat;
    const attrs = {
      fill,
      stroke,
      'stroke-width': selected.has(n.id) ? 3 : 1,
      'vector-effect': 'non-scaling-stroke',
    };
    g.append(
      rect
        ? shape('rect', {
            x,
            y,
            width: side && children.length ? Math.min(60, w * 0.21) + 2 : w,
            height: h,
            rx: side ? 3 : h * 0.25,
            ...attrs,
          })
        : shape('ellipse', { cx: x + w / 2, cy: y + h / 2, rx: w / 2, ry: h / 2, ...attrs }),
    );
    if (n.kind === 'core' || n.kind === 'fibre') {
      const innerColour = n.kind === 'fibre' ? '#d9f5ff' : '#c99664';
      const parent = nodes.find((v) => v.id === n.parent);
      if (side && parent?.kind === 'pair') {
        const lane = nodes.filter((v) => v.parent === parent.id).indexOf(n);
        const a = (lane === 0 ? 1 : -1) * h * 0.52,
          baseline = y + h / 2 + a;
        const line = Array.from({ length: 81 }, (_, i) => [
          x + (w * 0.9 * i) / 80,
          baseline - a * Math.cos((i * Math.PI) / 20),
        ])
          .map(([px, py], i) => (i ? 'L' : 'M') + px + ' ' + py)
          .join(' ');
        g.replaceChildren(
          title,
          shape('path', { d: line, fill: 'none', stroke, 'stroke-width': h * 0.43 + 3 }),
          shape('path', { d: line, fill: 'none', stroke: fill, 'stroke-width': h * 0.43 }),
        );
      }
      if (side)
        g.append(
          shape('rect', {
            x: x + w * 0.9,
            y: y + h * 0.33,
            width: w * 0.12,
            height: h * 0.34,
            fill: innerColour,
          }),
        );
      else {
        g.append(
          shape('ellipse', {
            cx: x + w / 2,
            cy: y + h / 2,
            rx: w * 0.22,
            ry: h * 0.22,
            fill: innerColour,
          }),
        );
        if (w > 23 && p.mark) {
          const text = shape('text', {
            x: x + w / 2,
            y: y + h / 2 + 3,
            'text-anchor': 'middle',
            'font-size': Math.min(11, w * 0.24),
            fill: '#242424',
          });
          text.textContent = p.mark;
          g.append(text);
        }
      }
    }
    if (!children.length || depth > 32) return;
    if (side) {
      const step = Math.min(60, w * 0.21),
        row = (h * 0.88) / children.length;
      children.forEach((c, i) =>
        draw(c, x + step, y + h * 0.06 + i * row, w - step + 3, row * 0.95, depth + 1),
      );
    } else if (children.length === 1)
      draw(children[0], x + w * 0.09, y + h * 0.09, w * 0.82, h * 0.82, depth + 1);
    else if (flat) {
      const size = Math.min((w * 0.88) / children.length, h * 0.76);
      children.forEach((c, i) =>
        draw(
          c,
          x + w * 0.06 + (i * w * 0.88) / children.length,
          y + (h - size) / 2,
          size * 0.93,
          size * 0.93,
          depth + 1,
        ),
      );
    } else if (children.length <= 6) {
      const r = Math.min(w, h) * 0.28,
        size = Math.min(w, h) * Math.min(0.43, 0.49 * Math.sin(Math.PI / children.length));
      children.forEach((c, i) => {
        const angle = (i * 2 * Math.PI) / children.length - Math.PI / 2;
        draw(
          c,
          x + w / 2 + r * Math.cos(angle) - size / 2,
          y + h / 2 + r * Math.sin(angle) - size / 2,
          size,
          size,
          depth + 1,
        );
      });
    } else {
      const cols = Math.ceil(Math.sqrt(children.length)),
        rows = Math.ceil(children.length / cols),
        size = Math.min((w * 0.7) / cols, (h * 0.7) / rows);
      children.forEach((c, i) => {
        const row = Math.floor(i / cols),
          len = Math.min(cols, children.length - row * cols);
        draw(
          c,
          x + w / 2 + ((i % cols) - len / 2) * size,
          y + h / 2 + (row - rows / 2) * size,
          size * 0.95,
          size * 0.95,
          depth + 1,
        );
      });
    }
  }
  const roots = nodes.filter((n) => !n.parent),
    height = (side ? 200 : 224) / Math.max(roots.length, 1);
  roots.forEach((n, i) => {
    const w = side ? 470 : n.fields.profile === 'Flat' ? 314 : height;
    draw(
      n,
      side ? 34 : (360 - w) / 2,
      18 + i * height,
      w,
      side ? height * 0.9 : n.fields.profile === 'Flat' ? height * 0.6 : height,
      0,
    );
  });
  return svg;
}
