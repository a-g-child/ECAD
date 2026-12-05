/** The grid follows the physical corners even when a rectangle was authored in reverse. */
import { rectangleBounds, type ExactPoint } from '../drawing/rectangle';
import type { CornerRadii } from '../drawing/rounded-rectangle';
import { lengthSpinBox } from './numeric-spin-box';
import { readDimension } from './dimensions';
import { element } from './ui';

function positions(points: ExactPoint[]) {
  const bounds = rectangleBounds(points);
  return (
    bounds &&
    points
      .slice(0, 4)
      .map(([x, y]) => (BigInt(y) === bounds.n ? 0 : 2) + (BigInt(x) === bounds.w ? 0 : 1))
  );
}

export function rectangleCorners(points: ExactPoint[], radii?: CornerRadii) {
  const order = positions(points);
  if (!order) return null;
  const root = element('div', 'rectangle-corners');
  const row = element('div', 'property-row');
  const grid = element('div', 'corner-grid');
  grid.setAttribute('role', 'group');
  grid.setAttribute('aria-label', 'Rounded corners');
  const enabled = [false, false, false, false];
  order.forEach((slot, i) => {
    enabled[slot] = BigInt(radii?.[i] ?? 0) > 0n;
  });
  const input = element('input', 'property-input');
  input.value = radii?.find((r) => BigInt(r) > 0n) ?? '2000';
  const radius = lengthSpinBox(input, 'Corner radius (µm)', {
    step: 100n,
    precision: 3,
    minimum: 1n,
  });
  for (const [slot, name] of ['Upper left', 'Upper right', 'Lower left', 'Lower right'].entries()) {
    const button = element('button', 'corner-toggle');
    button.type = 'button';
    button.title = name;
    button.setAttribute('aria-label', name);
    button.setAttribute('aria-pressed', String(enabled[slot]));
    const icon = element('span', 'corner-glyph');
    icon.style.transform = `rotate(${[0, 90, 270, 180][slot]}deg)`;
    button.append(icon);
    button.onclick = () => {
      enabled[slot] = !enabled[slot];
      button.setAttribute('aria-pressed', String(enabled[slot]));
      root.dispatchEvent(new Event('input', { bubbles: true }));
    };
    grid.append(button);
  }
  grid.firstElementChild?.setAttribute('data-rectangle-tool', 'fillet');
  row.append(element('span', 'property-label', 'Fillet corners'), grid);
  const field = element('label', 'property-row');
  field.append(element('span', 'property-label', 'Corner radius'), radius);
  const feedback = element('div', 'inspector-note');
  feedback.setAttribute('role', 'status');
  feedback.hidden = true;
  root.append(row, field, feedback);
  function invalid(message: string): never {
    feedback.textContent = message;
    feedback.hidden = false;
    input.setAttribute('aria-invalid', 'true');
    throw new Error(message);
  }
  return {
    root,
    read(outline: ExactPoint[]): CornerRadii | undefined {
      feedback.hidden = true;
      input.removeAttribute('aria-invalid');
      if (!enabled.some(Boolean)) return undefined;
      const next = positions(outline);
      if (!next)
        return invalid('Clear rounded corners before changing the outline to a different shape.');
      const text = readDimension(input);
      if (!/^\d+$/.test(text)) return invalid('Enter a positive corner radius.');
      const r = BigInt(text);
      if (r <= 0n || r > 4294967295n)
        return invalid('Enter a positive corner radius within the supported range.');
      const values = next.map((slot) => (enabled[slot] ? r : 0n));
      for (let i = 0; i < 4; i++) {
        const j = (i + 1) % 4;
        const diff =
          BigInt(outline[i][0]) - BigInt(outline[j][0]) ||
          BigInt(outline[i][1]) - BigInt(outline[j][1]);
        if (values[i] + values[j] > (diff < 0n ? -diff : diff))
          return invalid('Reduce the radius so the selected corners fit along each side.');
      }
      return values.map(String) as CornerRadii;
    },
  };
}
