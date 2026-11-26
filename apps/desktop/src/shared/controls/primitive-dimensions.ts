/** Exact endpoint entry relative to a primitive's accepted first point. */
import { formatLength, lengthUnit, parseLength, unitLabel } from './dimensions';
import { element } from './ui';
import type { ExactPoint } from '../drawing/rectangle';

// Keep the drafting constraint across successive lines in either editor.
let trackingMode = '';

export function polygonSidesControl() {
  const select = element('select', 'property-input');
  select.setAttribute('aria-label', 'Polygon sides');
  for (let sides = 3; sides <= 32; sides++) select.add(new Option(sides + ' sides', String(sides)));
  select.value = '6';
  return select;
}

export class PrimitiveDimensions {
  readonly polygonSides = polygonSidesControl();
  readonly lineSnap = element('select', 'property-input');
  readonly root = element('form', 'placement-coordinate-fields');
  readonly toggle = element('button', 'command-button');
  private label = element('span');
  private shortcut = element('kbd', 'ribbon-shortcut', 'Tab');
  private first = element('input', 'property-input');
  private second = element('input', 'property-input');
  private firstLabel = element('span');
  private secondLabel = element('span');
  private place = element('button', 'command-button', 'Place');
  private shape: 'line' | 'circle' | 'ellipse' | 'polygon' | 'rectangle' = 'line';
  private unit = lengthUnit();
  constructor(submit: () => void, cancel: () => void, toggleEntry: () => void) {
    this.lineSnap.setAttribute('aria-label', 'Line endpoint snap');
    this.lineSnap.title =
      'Choose a tracking angle or snap to nearby geometry. Hold Alt for free placement.';
    for (const [value, label] of [
      ['', 'Snap: Auto'],
      ['ortho', 'Ortho · horizontal / vertical'],
      ['polar15', 'Polar · 15°'],
      ['polar30', 'Polar · 30°'],
      ['polar45', 'Polar · 45°'],
      ['perpendicular', 'Perpendicular'],
      ['tangent', 'Tangent'],
      ['nearest', 'Nearest point'],
    ]) {
      this.lineSnap.add(new Option(label, value));
    }
    this.resetLineSnap();
    this.lineSnap.onchange = () => {
      const mode = this.lineSnap.value;
      trackingMode = mode === 'ortho' || mode.startsWith('polar') ? mode : '';
    };
    this.toggle.type = 'button';
    this.shortcut.setAttribute('aria-hidden', 'true');
    this.toggle.append(this.label, this.shortcut);
    this.toggle.onclick = toggleEntry;
    this.close();
    for (const [caption, input] of [
      [this.firstLabel, this.first],
      [this.secondLabel, this.second],
    ] as const) {
      const label = element('label');
      input.required = true;
      input.inputMode = 'decimal';
      label.append(caption, input);
      this.root.append(label);
    }
    this.place.type = 'submit';
    this.root.append(this.place);
    this.root.onsubmit = (event) => {
      event.preventDefault();
      submit();
    };
    this.root.onkeydown = (event) => {
      if (event.key === 'Escape' && !event.isComposing) {
        event.preventDefault();
        event.stopPropagation();
        cancel();
      }
    };
  }
  resetLineSnap() {
    this.lineSnap.value = trackingMode;
  }
  private setOpen(open: boolean) {
    this.root.hidden = !open;
    this.toggle.setAttribute('aria-expanded', String(open));
    this.label.textContent = open ? 'Use pointer' : 'Dimensions…';
    this.shortcut.hidden = open;
    this.toggle.title = open
      ? 'Continue from the same point using the pointer'
      : 'Enter exact dimensions (Tab)';
  }
  close() {
    this.setOpen(false);
  }
  open(shape: typeof this.shape, start: ExactPoint, end: ExactPoint) {
    this.shape = shape;
    const line = shape === 'line' || shape === 'polygon',
      circle = shape === 'circle';
    this.second.disabled = circle;
    this.second.closest('label')!.hidden = circle;
    this.unit = lengthUnit();
    const dx = BigInt(end[0]) - BigInt(start[0]),
      dy = BigInt(end[1]) - BigInt(start[1]);
    this.firstLabel.textContent =
      (circle || shape === 'polygon' ? 'Radius' : line ? 'Length' : 'Width') +
      ' (' +
      unitLabel() +
      ')';
    this.secondLabel.textContent = line ? 'Angle (°)' : 'Height (' + unitLabel() + ')';
    this.first.value =
      dx || dy
        ? formatLength(String(line || circle ? Math.round(Math.hypot(Number(dx), Number(dy))) : dx))
        : '';
    this.second.value = line
      ? String(Number(((Math.atan2(-Number(dy), Number(dx)) * 180) / Math.PI).toFixed(3)))
      : dy
        ? formatLength(String(dy))
        : '';
    this.setOpen(true);
    this.first.focus();
    this.first.select();
  }
  endpoint(start: ExactPoint): ExactPoint {
    let dx = BigInt(parseLength(this.first.value, this.unit));
    let dy: bigint;
    if (this.shape === 'circle') {
      if (dx <= 0n) throw new Error('Enter a positive radius.');
      dy = 0n;
    } else if (this.shape === 'line' || this.shape === 'polygon') {
      const length = Number(dx),
        angle = Number(this.second.value);
      if (length <= 0 || !Number.isSafeInteger(length))
        throw new Error(
          this.shape === 'polygon'
            ? 'Enter a positive polygon radius within the supported range.'
            : 'Enter a positive line length within the supported range.',
        );
      if (!this.second.value.trim() || !Number.isFinite(angle))
        throw new Error('Enter an angle in degrees.');
      const radians = ((angle % 360) * Math.PI) / 180;
      dx = BigInt(Math.round(length * Math.cos(radians)));
      dy = BigInt(Math.round(-length * Math.sin(radians)));
    } else {
      dy = BigInt(parseLength(this.second.value, this.unit));
      if (!dx || !dy) throw new Error('Width and height must both be nonzero.');
    }
    return [String(BigInt(start[0]) + dx), String(BigInt(start[1]) + dy)];
  }
}
