/** Display-only hierarchy glyphs; cable inspection and navigation retain captured source identities. */
import type { HierarchyScene } from '../../bridge/hierarchy-types';
import { overviewStroke } from '../../shared/cable-class-colours';
export function renderHierarchy(
  svg: SVGSVGElement,
  scene: HierarchyScene,
  follow: (kind: string, id: string) => void,
  inspect: (c: HierarchyScene['cables'][number]) => void,
) {
  const make = (tag: string, attrs: Record<string, string | number> = {}) => {
    const n = document.createElementNS('http://www.w3.org/2000/svg', tag);
    for (const [k, v] of Object.entries(attrs)) n.setAttribute(k, String(v));
    return n;
  };
  const root = make('g', { 'data-hierarchy-sheet': scene.sheet });
  const label = (text: string, x: number, y: number, size = 3) => {
    const n = make('text', {
      x,
      y,
      'font-size': size,
      fill: 'currentColor',
      'font-family': 'sans-serif',
    });
    n.textContent = text;
    return n;
  };
  const interactive = (group: SVGElement, name: string, run: () => void) => {
    group.setAttribute('role', 'button');
    group.setAttribute('tabindex', '0');
    group.setAttribute('aria-label', name);
    group.addEventListener('pointerdown', (e) => e.stopPropagation());
    group.addEventListener('click', (e) => {
      e.stopPropagation();
      run();
    });
    // SVG buttons own input like native buttons; IME/repeats cannot activate links.
    group.addEventListener('keydown', (e) => {
      e.stopPropagation();
      if (e.key === 'Enter' || e.key === ' ') {
        e.preventDefault();
        if (!e.isComposing && !e.repeat) run();
      }
    });
  };
  for (const c of scene.cables) {
    const g = make('g', { 'data-hierarchy-cable': c.id });
    const points = c.points.map((p) => p.join(',')).join(' ');
    g.append(
      make('polyline', {
        points,
        fill: 'none',
        stroke: overviewStroke(c.class),
        'stroke-width': 0.6,
      }),
      make('polyline', { points, fill: 'none', stroke: 'transparent', 'stroke-width': 5 }),
    );
    const a = c.points[0],
      b = c.points.at(-1)!;
    g.append(
      label(`${c.label} · ${c.cores.length} cores`, (a[0] + b[0]) / 2, (a[1] + b[1]) / 2 - 2),
    );
    interactive(g, `Cable overview ${c.label}`, () => inspect(c));
    root.append(g);
  }
  for (const n of scene.nodes) {
    const [x, y] = n.position,
      g = make('g', { 'data-hierarchy-node': n.key });
    g.append(
      make('rect', {
        x,
        y,
        width: 40,
        height: 24,
        rx: 1,
        fill: 'white',
        stroke: 'currentColor',
        'stroke-width': 0.4,
      }),
      label(n.label, x + 2, y + 6),
    );
    const portText = n.ports.map((p) => p.label).join(' · ');
    g.append(
      label(portText.length > 40 ? portText.slice(0, 37) + '…' : portText, x + 2, y + 12, 2.2),
    );
    if (n.detail) g.append(label('Open detail →', x + 2, y + 20, 2.5));
    const title = make('title');
    title.textContent = `${n.label} · ${n.key}\n${n.ports.map((p) => `${p.label} · terminal ${p.terminal}`).join('\n')}`;
    g.append(title);
    if (n.detail)
      interactive(g, `Open detail ${n.label}`, () =>
        follow('detail', n.key.slice(n.key.indexOf(':') + 1)),
      );
    root.append(g);
  }
  for (const m of scene.markers) {
    const [x, y] = m.position,
      g = make('g', { 'data-hierarchy-continuation': m.id });
    g.append(
      make('rect', {
        x,
        y,
        width: 30,
        height: 6,
        fill: 'white',
        stroke: 'currentColor',
        'stroke-width': 0.3,
      }),
      label(m.label, x + 1, y + 4, 2.5),
    );
    interactive(g, `Follow interface ${m.label}`, () => follow('continuation', m.id));
    root.append(g);
  }
  svg.append(root);
}
