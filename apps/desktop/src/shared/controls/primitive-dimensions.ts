import { element } from './ui';

// Keep the drafting constraint across successive lines in either editor.
let trackingMode = '';

export function polygonSidesControl() {
  const select = element('select', 'property-input');
  select.setAttribute('aria-label', 'Polygon sides');
  for (let sides = 3; sides <= 32; sides++) select.add(new Option(sides + ' sides', String(sides)));
  select.value = '6';
  return select;
}

export function lineSnapControl() {
  const select = element('select', 'property-input');
  select.setAttribute('aria-label', 'Line endpoint snap');
  select.title = 'Choose a tracking angle or snap to nearby geometry. Hold Alt for free placement.';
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
    select.add(new Option(label, value));
  }
  select.value = trackingMode;
  select.onchange = () => {
    const mode = select.value;
    trackingMode = mode === 'ortho' || mode.startsWith('polar') ? mode : '';
  };
  return select;
}
