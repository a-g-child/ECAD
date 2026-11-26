/** Complete measured SVG face/table layout, sharing text rendering and keeping all contact rows visible. */
import type { LabelScene } from '../../bridge/connection-label-types';
import { renderText } from '../../text';
import { textAppearance, textAnchorBaseline } from '../../text-appearance';
export function renderConnectionLabel(
  svg: SVGSVGElement,
  s: LabelScene,
  edit?: () => void,
  bounds?: { x: number; y: number; width: number; height: number },
  reserved: { x: number; y: number; width: number; height: number }[] = [],
) {
  const make = (tag: string, attrs: Record<string, string | number> = {}) => {
    const n = document.createElementNS('http://www.w3.org/2000/svg', tag);
    for (const [k, v] of Object.entries(attrs)) n.setAttribute(k, String(v));
    return n;
  };
  const g = make('g', { 'data-connection-label': s.id });
  svg.append(g);
  const size = s.text_height,
    leading = size * 1.4;
  const appearance = textAppearance(s.text_format, s.font, size, s.text_colour);
  let textParent = g;
  let lastTextBottom = 0;
  const text = (value: string, x: number, y: number, width?: number) => {
    const t = make('text', { 'font-size': size, ...appearance.attrs });
    textParent.append(t);
    t.style.whiteSpace = 'pre';
    let lines: string[] = [];
    for (const line of value.split(/\r\n?|\n/)) {
      if (!width) {
        lines.push(line);
        continue;
      }
      let current = '';
      for (const char of line) {
        t.textContent = current + char;
        if ((t as SVGTextElement).getComputedTextLength() > width && current) {
          lines.push(current);
          current = char;
        } else current += char;
      }
      lines.push(current);
    }
    t.textContent = '';
    const x0 =
      x +
      (s.text_format.horizontal === 'center'
        ? (width ?? 0) / 2
        : s.text_format.horizontal === 'right'
          ? (width ?? 0)
          : 0);
    const joined = lines.join('\n');
    const extent = (lines.length - 1) * size * 1.3;
    const offset = width
      ? s.text_format.vertical === 'middle'
        ? extent / 2
        : s.text_format.vertical === 'bottom'
          ? extent
          : 0
      : 0;
    const baseline = textAnchorBaseline(joined, y + offset, size, s.text_format.vertical);
    renderText(t, joined, x0, baseline, size);
    const glyphs = (t as SVGGraphicsElement).getBBox();
    lastTextBottom = glyphs.y + glyphs.height;
    return Math.max(leading, lines.length * leading, glyphs.height + leading * 0.3);
  };
  let [x, y] = s.origin;
  type Rect = { x: number; y: number; width: number; height: number };
  const intersects = (a: Rect, b: Rect) =>
    a.x < b.x + b.width && a.x + a.width > b.x && a.y < b.y + b.height && a.y + a.height > b.y;
  const occupied: Rect[] = s.contacts.map((c) => ({
    x: c.position[0] - c.radius - s.width / 2,
    y: c.position[1] - c.radius - s.width / 2,
    width: 2 * c.radius + s.width,
    height: 2 * c.radius + s.width,
  }));
  let crowded = false;
  if (s.composition !== 'table') {
    for (const path of s.outlines)
      g.append(
        make('polyline', {
          points: path.map((p) => p.join(',')).join(' '),
          fill: 'none',
          stroke: s.colour,
          'stroke-width': s.width,
        }),
      );
    for (const c of [...s.contacts].sort(
      (a, b) =>
        new Intl.Collator('en', { numeric: true }).compare(a.identifier, b.identifier) ||
        a.id.localeCompare(b.id),
    )) {
      const [cx, cy] = c.position;
      const node = make('g', { 'data-contact': c.id });
      node.append(
        make('circle', {
          cx,
          cy,
          r: c.radius,
          fill: c.kind === 'pin' ? s.colour : 'none',
          stroke: s.colour,
          'stroke-width': s.width,
        }),
      );
      g.append(node);
      const caption = make('text', {
        'font-size': size,
        ...appearance.attrs,
        'text-anchor': 'start',
        'data-contact-label': c.id,
      });
      g.append(caption);
      renderText(caption, c.identifier, 0, 0, size);
      const b = (caption as SVGGraphicsElement).getBBox(),
        gap = Math.max(size * 0.3, s.width * 1.5);
      const candidates = [
        { x: cx - b.width / 2, y: cy - c.radius - gap - b.height },
        { x: cx + c.radius + gap, y: cy - b.height / 2 },
        { x: cx - b.width / 2, y: cy + c.radius + gap },
        { x: cx - c.radius - gap - b.width, y: cy - b.height / 2 },
      ].map((p) => ({ ...p, width: b.width, height: b.height }));
      const free = candidates.find((p) => !occupied.some((o) => intersects(p, o)));
      crowded ||= !free;
      const chosen = free ?? candidates[0];
      occupied.push(chosen);
      caption.setAttribute('transform', `translate(${chosen.x - b.x} ${chosen.y - b.y})`);
    }
    const box = (g as SVGGElement).getBBox();
    y = Math.max(y, box.y + box.height + leading * 2);
  }
  const faceBox = (g as SVGGElement).getBBox();
  const header = make('g');
  g.append(header);
  textParent = header;
  let headingY = 0;
  headingY += text(s.title, x, headingY, 120);
  text(s.face, x, headingY, 120);
  const hb = (header as SVGGElement).getBBox();
  const headerOffset =
    s.composition === 'table'
      ? s.origin[1] - hb.y
      : Math.min(s.origin[1], faceBox.y) - leading - (hb.y + hb.height);
  header.setAttribute('transform', `translate(0 ${headerOffset})`);
  textParent = g;
  y = Math.max(y, hb.y + hb.height + headerOffset + leading * 2);
  if (s.composition !== 'face') {
    const tableX = x,
      tableWidth = 145;
    for (const c of [...s.contacts].sort(
      (a, b) =>
        new Intl.Collator('en', { numeric: true }).compare(a.identifier, b.identifier) ||
        a.id.localeCompare(b.id),
    )) {
      const top = y;
      let bottom = top;
      const h1 = text(`${c.identifier} · ${c.terminal}`, tableX + 2, y + leading, tableWidth - 4);
      bottom = Math.max(bottom, lastTextBottom);
      y += h1 + leading;
      for (const line of c.connections) {
        y += text(line, tableX + 4, y, tableWidth - 6);
        bottom = Math.max(bottom, lastTextBottom);
      }
      y = Math.max(bottom + size * 0.5, top + size * 3);
      const border = make('rect', {
        x: tableX,
        y: top,
        width: tableWidth,
        height: y - top,
        fill: 'none',
        stroke: s.colour,
        'stroke-width': s.width,
      });
      g.insertBefore(border, g.firstChild);
    }
  }
  if (crowded) {
    g.setAttribute('data-identifier-overlap', 'true');
    y +=
      text('Contact identifiers overlap · adjust profile or text size', x, y + leading, 145) +
      leading;
  }
  if (edit) {
    g.setAttribute('role', 'button');
    g.setAttribute('tabindex', '0');
    g.setAttribute('aria-label', `Edit connection label ${s.title}`);
    g.addEventListener('pointerdown', (e) => e.stopPropagation());
    g.addEventListener('contextmenu', (e) => {
      e.preventDefault();
      e.stopPropagation();
      edit();
    });
    g.addEventListener('click', (e) => {
      e.stopPropagation();
      edit();
    });
    g.addEventListener('keydown', (e) => {
      e.stopPropagation();
      if (e.key === 'Enter' || e.key === ' ') {
        e.preventDefault();
        if (!e.repeat && !e.isComposing) edit();
      }
    });
  }
  const b = (g as SVGGElement).getBBox();
  const ink = {
    x: b.x - s.width / 2,
    y: b.y - s.width / 2,
    width: b.width + s.width,
    height: b.height + s.width,
  };
  const warnings: string[] = [];
  if (
    bounds &&
    (ink.x < bounds.x ||
      ink.y < bounds.y ||
      ink.x + ink.width > bounds.x + bounds.width ||
      ink.y + ink.height > bounds.y + bounds.height)
  ) {
    g.setAttribute('data-overflow', 'true');
    warnings.push('Label exceeds this sheet · all rows retained');
  }
  if (reserved.some((r) => intersects(ink, r))) {
    g.setAttribute('data-template-overlap', 'true');
    warnings.push('Label overlaps title-block or template fields · move or resize it');
  }
  if (warnings.length) {
    const note = make('g');
    g.append(note);
    textParent = note;
    let baseline = 0;
    for (const warning of warnings) baseline += text(warning, x, baseline, 145);
    const nb = (note as SVGGElement).getBBox();
    note.setAttribute('transform', `translate(0 ${b.y - leading - nb.y - nb.height})`);
    g.setAttribute('aria-description', warnings.join('. '));
  }
  return g as SVGGElement;
}
