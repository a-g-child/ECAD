import { netNameInput } from './net-name-input';
/** Place a logical tag on the drawing, resolving ambiguous strokes and cable cores explicitly. */
import { element } from './shared/controls/ui';
import { errorText } from './bridge/transport';
import type { SceneRow, Snapshot } from './bridge/types';
import { sheetGridContext } from './shared/drawing/grid';
import { dimensionGridPoint, editorGridPoint } from './shared/drawing/grid-pointer';
import { visibleCanvasRect } from './workspace/canvas-viewport';

type Point = [number, number];
export type NetAttachment =
  | { kind: 'free'; x: string; y: string }
  | { kind: 'wire'; route: string; along: string }
  | { kind: 'cable'; cable: string; along: string }
  | { kind: 'core'; cable: string; conductor: string; along: string };
export interface PlacedNetLabel {
  id: string;
  view: string;
  net: string;
  attachment: NetAttachment;
}

function segments(points: Point[]) {
  return points.slice(1).map(([x, y], i) => {
    const [ax, ay] = points[i];
    const dx = x - ax,
      dy = y - ay;
    return { ax, ay, dx, dy, length: Math.hypot(dx, dy) };
  });
}

export function labelGridPoint(svg: SVGSVGElement, e: PointerEvent): Point | null {
  const raw = editorGridPoint(svg, e, sheetGridContext);
  if (!raw) return null;
  const [x, y] = dimensionGridPoint(String(raw.x), String(raw.y), raw.grid);
  return [Number(x) / 1000, Number(y) / 1000];
}

function nearest(points: Point[], p: Point, snapped: Point) {
  const spans = segments(points);
  let total = 0,
    best = Infinity,
    distance = 0;
  for (const { ax, ay, dx, dy, length } of spans) {
    if (!length) continue;
    const t = Math.max(0, Math.min(1, ((p[0] - ax) * dx + (p[1] - ay) * dy) / (length * length)));
    const d = Math.hypot(p[0] - ax - t * dx, p[1] - ay - t * dy);
    if (d < best) {
      best = d;
      const along = ((snapped[0] - ax) * dx + (snapped[1] - ay) * dy) / (length * length);
      distance = total + Math.max(0, Math.min(1, along)) * length;
    }
    total += length;
  }
  return { distance: best, along: String(Math.round((10000 * distance) / total)) };
}

function location(a: NetAttachment, rows: SceneRow[]): Point | null {
  if (a.kind === 'free') return [Number(a.x) / 1000, Number(a.y) / 1000];
  const row = rows.find((r) =>
    a.kind === 'wire'
      ? r.target.kind === 'route' && r.target.id === a.route
      : r.target.kind === 'cable' && r.target.id === a.cable,
  );
  if (!row) return null;
  const spans = segments(row.points);
  let distance = (Number(a.along) / 10000) * spans.reduce((sum, s) => sum + s.length, 0);
  for (const { ax, ay, dx, dy, length } of spans) {
    if (length && distance <= length)
      return [ax + (dx * distance) / length, ay + (dy * distance) / length];
    distance -= length;
  }
  return row.points.at(-1) ?? null;
}

function tag(svg: SVGSVGElement, name: string, p: Point, kind: NetAttachment['kind']) {
  const ns = 'http://www.w3.org/2000/svg';
  const group = document.createElementNS(ns, 'g');
  group.setAttribute('transform', `translate(${p.join(' ')})`);
  group.style.pointerEvents = 'none';
  const lead = document.createElementNS(ns, 'line');
  lead.setAttribute('x2', '3');
  lead.setAttribute('stroke', 'var(--paper-ink)');
  lead.setAttribute('stroke-width', '0.4');
  const pin = document.createElementNS(ns, 'circle');
  pin.classList.add('global-label-pin');
  pin.setAttribute('r', '0.85');
  pin.setAttribute('stroke', 'var(--paper-ink)');
  pin.setAttribute('stroke-width', '0.35');
  pin.setAttribute('fill', kind === 'free' ? 'var(--paper)' : 'var(--paper-ink)');
  const path = document.createElementNS(ns, 'path');
  const text = document.createElementNS(ns, 'text');
  text.textContent = name;
  text.setAttribute('x', '6');
  text.setAttribute('y', '0.8');
  text.setAttribute('font-size', '2.5');
  text.setAttribute('fill', 'var(--paper-ink)');
  group.append(lead, path, text, pin);
  svg.append(group);
  const width = text.getComputedTextLength() + 7;
  path.setAttribute('d', `M3 0 L5 -2 H${width} V2 H5 Z`);
  path.setAttribute('fill', 'var(--paper)');
  path.setAttribute('stroke', 'var(--paper-ink)');
  path.setAttribute('stroke-width', '0.3');
  return group;
}

export function paintGlobalLabels(
  svg: SVGSVGElement,
  labels: PlacedNetLabel[],
  names: Map<string, string>,
  rows: SceneRow[],
  bind: (group: SVGGElement, l: PlacedNetLabel, name: string) => void,
) {
  for (const l of labels) {
    const p = location(l.attachment, rows);
    if (p) {
      const name = names.get(l.net)!;
      bind(tag(svg, name, p, l.attachment.kind), l, name);
    }
  }
}

export function placeNetLabel(
  svg: SVGSVGElement,
  snapshot: Snapshot,
  view: string,
  net: string | null,
  commit: (attachment: NetAttachment, name?: string) => Promise<void>,
  drop?: PointerEvent,
  repeat?: () => void,
) {
  const bounds = svg.getBoundingClientRect(),
    safe = visibleCanvasRect(svg);
  const dialog = element('dialog', 'net-placement');
  dialog.setAttribute('aria-label', 'Place global label');
  Object.assign(dialog.style, {
    left: `${bounds.left + safe.x}px`,
    top: `${bounds.top + safe.y}px`,
    width: `${safe.width}px`,
    height: `${safe.height}px`,
  });
  const bar = element('div', 'net-placement-bar');
  const name = net === null ? 'Global label' : new Map(snapshot.named_nets).get(net)!;
  const hint = element('span', '', 'Click paper, a wire or a cable');
  const choice = element('select', 'property-input');
  choice.setAttribute('aria-label', 'Connection');
  const apply = element('button', 'plain', 'Attach');
  const cancel = element('button', 'plain', 'Cancel');
  cancel.onclick = () => dialog.close();
  apply.hidden = choice.hidden = true;
  bar.append(element('strong', '', name), hint, choice, apply, cancel);
  dialog.append(bar);
  document.body.append(dialog);
  dialog.showModal();
  const rows = snapshot.scene.filter(
    (r) => r.view === view && (r.target.kind === 'route' || r.cable_symbols),
  );
  let preview: SVGGElement | undefined,
    busy = false;
  dialog.onclose = () => {
    preview?.remove();
    dialog.remove();
  };
  dialog.oncancel = (e) => {
    if (busy) e.preventDefault();
  };
  let naming = false;
  const submit = async (a: NetAttachment, typed?: string) => {
    if (busy) return;
    busy = true;
    cancel.disabled = apply.disabled = true;
    try {
      await commit(a, typed);
      dialog.close();
      repeat?.();
    } catch (e) {
      hint.textContent = errorText(e);
    } finally {
      busy = false;
      cancel.disabled = apply.disabled = false;
    }
  };
  function pick(e: PointerEvent) {
    const matrix = svg.getScreenCTM();
    const rect = dialog.getBoundingClientRect();
    if (
      !matrix ||
      e.clientX < rect.left ||
      e.clientX > rect.right ||
      e.clientY < rect.top ||
      e.clientY > rect.bottom
    )
      return;
    const point = new DOMPoint(e.clientX, e.clientY).matrixTransform(matrix.inverse());
    const p: Point = [point.x, point.y];
    const snapped = labelGridPoint(svg, e);
    if (!snapped) return;
    const hits = rows
      .map((row) => ({ row, ...nearest(row.points, p, snapped) }))
      .filter((hit) => hit.distance <= 7 / Math.hypot(matrix.a, matrix.b))
      .sort((a, b) => a.distance - b.distance);
    const options: { name: string; attachment: NetAttachment }[] = [];
    for (const { row, along } of hits) {
      if (row.target.kind === 'route')
        options.push({
          name: row.label,
          attachment: { kind: 'wire', route: row.target.id, along },
        });
      else {
        options.push({
          name: row.label + ' · Cable reference',
          attachment: { kind: 'cable', cable: row.target.id, along },
        });
        for (const [core, caption] of snapshot.cable_cores[row.target.id] ?? [])
          options.push({
            name: row.label + ' · ' + caption,
            attachment: { kind: 'core', cable: row.target.id, conductor: core, along },
          });
      }
    }
    const [x, y] = snapped.map((v) => Math.round(v * 1000));
    if (!hits.length && Number.isSafeInteger(x) && Number.isSafeInteger(y))
      options.push({
        name: 'Free label',
        attachment: { kind: 'free', x: String(x), y: String(y) },
      });
    return { p, options, needsChoice: options.length > 1 || hits.some((h) => h.row.cable_symbols) };
  }
  dialog.onpointermove = (e) => {
    if (e.target !== dialog || busy || naming || !choice.hidden) return;
    const picked = pick(e);
    if (!picked) return;
    preview?.remove();
    preview = tag(
      svg,
      name,
      (picked.options[0] && location(picked.options[0].attachment, rows)) || picked.p,
      picked.options[0]?.attachment.kind ?? 'free',
    );
    preview.setAttribute('opacity', '0.7');
  };
  const accept = (e: PointerEvent) => {
    if (busy || naming) return;
    const picked = pick(e);
    if (!picked) return;
    const { options, needsChoice } = picked;
    apply.hidden = choice.hidden = true;
    if (!options.length) {
      hint.textContent = 'Choose a position within the drawing';
      return;
    }
    if (net === null) {
      naming = true;
      const current = () => options[needsChoice ? choice.selectedIndex : 0].attachment;
      if (needsChoice) {
        choice.replaceChildren(...options.map((o, i) => new Option(o.name, String(i))));
        choice.hidden = false;
      }
      const redraw = () => {
        preview?.remove();
        preview = tag(
          svg,
          entry.input.value || name,
          location(current(), rows) ?? picked.p,
          current().kind,
        );
      };
      const entry = netNameInput(
        snapshot.named_nets.map(([, n]) => n),
        (typed) => void submit(current(), typed),
      );
      entry.input.addEventListener('input', redraw);
      choice.onchange = redraw;
      hint.textContent = '';
      apply.textContent = 'Place';
      apply.hidden = false;
      apply.onclick = () => {
        if (entry.input.value.trim()) void submit(current(), entry.input.value.trim());
        else entry.input.focus();
      };
      const keys = element('small', '', 'Tab completes · Shift cycles');
      bar.replaceChildren(entry.root, ...(needsChoice ? [choice] : []), apply, cancel, keys, hint);
      bar.classList.add('net-name-bar');
      const rect = dialog.getBoundingClientRect();
      bar.style.left =
        Math.max(0, Math.min(e.clientX - rect.left + 8, rect.width - bar.offsetWidth)) + 'px';
      bar.style.top =
        Math.max(0, Math.min(e.clientY - rect.top + 8, rect.height - bar.offsetHeight - 100)) +
        'px';
      entry.input.focus();
      redraw();
      return;
    }
    if (!needsChoice) {
      void submit(options[0].attachment);
      return;
    }
    hint.textContent = 'Choose the connection';
    choice.replaceChildren(...options.map((o, i) => new Option(o.name, String(i))));
    choice.onchange = () => {
      preview?.remove();
      const p = location(options[choice.selectedIndex].attachment, rows);
      if (p) preview = tag(svg, name, p, options[choice.selectedIndex].attachment.kind);
    };
    choice.dispatchEvent(new Event('change'));
    choice.hidden = apply.hidden = false;
    apply.onclick = () => void submit(options[choice.selectedIndex].attachment);
    choice.focus();
  };
  dialog.onpointerdown = (e) => {
    if (e.target === dialog && e.button === 0) accept(e);
  };
  if (drop) accept(drop);
}
