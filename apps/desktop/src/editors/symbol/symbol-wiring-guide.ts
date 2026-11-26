/** Schematic wiring intersections in symbol-local coordinates, assuming an on-grid placement origin. */
import type { GridCapture } from '../../shared/drawing/grid-pointer';
import type { SymbolPin } from '../../bridge/types';
import { formatLength, unitLabel } from '../../shared/controls/dimensions';
import { element } from '../../shared/controls/ui';
import { drawingGrid, sheetGridContext } from '../../shared/drawing/grid';

const ns = 'http://www.w3.org/2000/svg';
const preference = 'ecad.symbol-wiring-guide.v1';
let serial = 0;
function graphic(tag: string, attrs: Record<string, string | number>) {
  const node = document.createElementNS(ns, tag);
  for (const [key, value] of Object.entries(attrs)) node.setAttribute(key, String(value));
  return node;
}
function nearest(value: bigint, step: bigint) {
  const positive = value < 0n ? -value : value;
  const rounded = ((positive + step / 2n) / step) * step;
  return value < 0n ? -rounded : rounded;
}
export class SymbolWiringGuide {
  readonly panel = element('div', 'symbol-grid-controls');
  private snap = element('input');
  private toggle = element('input');
  private caption = element('span');
  private report = element('div', 'settings-note');
  private locate = element('button', 'command-button');
  private id = `symbol-wiring-grid-${++serial}`;
  constructor(refresh: () => void, locatePin: (id: string) => void) {
    this.snap.type = this.toggle.type = 'checkbox';
    this.toggle.checked = true;
    try {
      this.snap.checked = localStorage.getItem('ecad.symbol-pin-snap.v1') === 'on';
      this.toggle.checked = localStorage.getItem(preference) !== 'off';
    } catch {
      /* Use the session preference. */
    }
    const label = element('label');
    label.title =
      'Shows where pins meet the schematic grid when the symbol origin is placed on an intersection.';
    label.append(this.toggle, this.caption);
    const snapLabel = element('label');
    snapLabel.title =
      'Snap the connection point when placing or dragging a pin. Hold Alt for free placement.';
    snapLabel.append(this.snap, 'Snap pins to schematic grid');
    this.locate.type = 'button';
    this.locate.hidden = true;
    this.locate.onclick = () => {
      const id = this.locate.dataset.pin;
      if (id) locatePin(id);
    };
    this.panel.append(label, snapLabel, this.report, this.locate);
    this.snap.onchange = () => {
      try {
        localStorage.setItem('ecad.symbol-pin-snap.v1', this.snap.checked ? 'on' : 'off');
      } catch {
        /* Keep the session choice. */
      }
    };
    this.toggle.onchange = () => {
      try {
        localStorage.setItem(preference, this.toggle.checked ? 'on' : 'off');
      } catch {
        /* Keep this session's choice. */
      }
      refresh();
    };
  }
  pinGrid(suppressed: boolean): GridCapture | undefined {
    if (!this.snap.checked) return undefined;
    const { spacing } = drawingGrid(sheetGridContext);
    // One pitch covers the diagonal distance to the nearest intersection at any zoom.
    return { grid: { enabled: true, spacing }, tolerance_um: Number(spacing), suppressed };
  }
  paint(svg: SVGSVGElement, pins: SymbolPin[], selected?: string) {
    svg.querySelectorAll('[data-wiring-guide]').forEach((node) => node.remove());
    const step = BigInt(drawingGrid(sheetGridContext).spacing);
    this.caption.textContent = `Schematic pin grid · ${formatLength(String(step))} ${unitLabel()}`;
    this.report.hidden = !this.toggle.checked;
    this.locate.hidden = true;
    if (!this.toggle.checked) return;
    const matrix = svg.getScreenCTM();
    const scale = matrix && Math.hypot(matrix.a, matrix.b);
    if (!matrix || !scale) return;
    const rect = svg.getBoundingClientRect();
    const inverse = matrix.inverse();
    const a = new DOMPoint(rect.left, rect.top).matrixTransform(inverse);
    const b = new DOMPoint(rect.right, rect.bottom).matrixTransform(inverse);
    const layer = () =>
      graphic('g', { 'data-wiring-guide': '', 'pointer-events': 'none', 'aria-hidden': 'true' });
    const grid = layer();
    let pitch = Number(step) / 1000;
    while (pitch * scale < 9) pitch *= 5;
    const pattern = graphic('pattern', {
      id: this.id,
      patternUnits: 'userSpaceOnUse',
      viewBox: `0 0 ${pitch} ${pitch}`,
      width: pitch,
      height: pitch,
      x: -pitch / 2,
      y: -pitch / 2,
    });
    const mid = pitch / 2,
      arm = 3.5 / scale;
    pattern.append(
      graphic('path', {
        d: `M ${mid - arm} ${mid} h ${2 * arm} M ${mid} ${mid - arm} v ${2 * arm}`,
        stroke: 'var(--symbol-wiring-grid)',
        opacity: 0.9,
        'stroke-width': 1.5 / scale,
      }),
    );
    const defs = graphic('defs', {});
    defs.append(pattern);
    grid.append(
      defs,
      graphic('rect', {
        x: a.x,
        y: a.y,
        width: b.x - a.x,
        height: b.y - a.y,
        fill: `url(#${this.id})`,
      }),
    );
    svg.prepend(grid);
    const markers = layer();
    const offGrid: SymbolPin[] = [];
    let detail = '';
    for (const pin of pins) {
      const [x, y] = pin.position.map(BigInt);
      if (x % step === 0n && y % step === 0n) continue;
      offGrid.push(pin);
      markers.append(
        graphic('circle', {
          cx: Number(x) / 1000,
          cy: Number(y) / 1000,
          r: 1.25 + 2 / scale,
          fill: 'none',
          stroke: 'var(--symbol-warning)',
          'stroke-width': 1.5 / scale,
          'stroke-dasharray': `${3 / scale} ${2 / scale}`,
          'data-off-grid-pin': pin.id,
        }),
      );
      if (pin.id === selected)
        detail = `Pin ${pin.label || 'connection'} · nearest X ${formatLength(String(nearest(x, step)))}, Y ${formatLength(String(nearest(y, step)))} ${unitLabel()}`;
    }
    svg.append(markers);
    const count = offGrid.length;
    if (count) {
      const index = offGrid.findIndex((pin) => pin.id === selected);
      const next = offGrid[(index + 1) % count];
      this.locate.hidden = false;
      this.locate.dataset.pin = next.id;
      this.locate.textContent = count > 1 ? 'Locate next off-grid pin' : 'Locate off-grid pin';
      this.locate.title =
        'Select and reveal ' + (next.label ? 'pin ' + next.label : 'unlabelled pin');
    }
    this.report.textContent =
      detail ||
      (count
        ? `${count} ${count === 1 ? 'pin' : 'pins'} off schematic grid`
        : pins.length
          ? 'All pins on schematic grid'
          : '');
  }
}
