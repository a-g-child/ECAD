/** Exact engineering stepping. Typing and repeated steps use the owner's pending field transaction. */
import {
  dimension,
  dimensionSummary,
  formatLength,
  readDimension,
  writeDimension,
} from './dimensions';
import { element } from './ui';

interface SpinRange {
  step: bigint;
  minimum?: bigint;
  maximum?: bigint;
}

/** Lengths step in exact micrometres and display using the current workspace unit. */
export function lengthSpinBox(
  input: HTMLInputElement,
  name: string,
  options: SpinRange & { precision: number },
) {
  dimension(input, name, undefined, options.precision);
  return numericSpinBox(
    input,
    name,
    options,
    {
      read: () => readDimension(input),
      write: (value) => writeDimension(input, value.toString()),
      display: (value) => formatLength(value.toString()),
    },
    dimensionSummary([], '', 'spin-unit'),
  );
}

/** A quantity supplies its own exact tick conversion and optional unit suffix. */
export function numericSpinBox(
  input: HTMLInputElement,
  name: string,
  options: SpinRange,
  quantity: {
    read: () => string;
    write: (ticks: bigint) => void;
    display: (ticks: bigint) => string;
  },
  unit?: HTMLElement,
) {
  const root = element('div', 'numeric-spin');
  root.dataset.propertyComposite = '';
  input.setAttribute('role', 'spinbutton');
  const announce = () => {
    const value = quantity.read();
    if (/^[+-]?\d+$/.test(value)) {
      const ticks = BigInt(value);
      const display = quantity.display(ticks);
      input.setAttribute('aria-valuenow', display);
      input.setAttribute(
        'aria-valuetext',
        [display, unit?.textContent?.trim()].filter(Boolean).join(' '),
      );
      if (
        (options.minimum !== undefined && ticks < options.minimum) ||
        (options.maximum !== undefined && ticks > options.maximum)
      )
        input.setAttribute('aria-invalid', 'true');
    } else {
      input.removeAttribute('aria-valuenow');
      input.setAttribute('aria-valuetext', input.value || input.placeholder);
    }
  };
  const step = (direction: bigint) => {
    const raw = quantity.read();
    if (raw && !/^[+-]?\d+$/.test(raw)) return;
    let next = BigInt(raw || '0') + direction * options.step;
    if (options.minimum !== undefined && next < options.minimum) next = options.minimum;
    if (options.maximum !== undefined && next > options.maximum) next = options.maximum;
    quantity.write(next);
    input.dispatchEvent(new Event('input', { bubbles: true }));
  };
  const arrows = element('span', 'spin-arrows');
  for (const [direction, caption] of [
    [1n, 'Increase'],
    [-1n, 'Decrease'],
  ] as const) {
    const button = element('button', 'plain', direction > 0 ? '▴' : '▾');
    button.type = 'button';
    button.tabIndex = -1;
    button.title = caption + ' ' + name.split(' (')[0];
    button.setAttribute('aria-label', button.title);
    button.onmousedown = (event) => event.preventDefault();
    button.onclick = () => {
      input.focus();
      step(direction);
    };
    arrows.append(button);
  }
  input.addEventListener('keydown', (event) => {
    if (event.isComposing || !['ArrowUp', 'ArrowDown'].includes(event.key)) return;
    event.preventDefault();
    event.stopPropagation();
    step(event.key === 'ArrowUp' ? 1n : -1n);
  });
  input.addEventListener(
    'wheel',
    (event) => {
      if (document.activeElement !== input || !event.deltaY || event.ctrlKey || event.metaKey)
        return;
      event.preventDefault();
      step(event.deltaY < 0 ? 1n : -1n);
    },
    { passive: false },
  );
  input.addEventListener('input', announce);
  input.addEventListener('dimensiondisplaychange', announce);
  announce();
  root.append(input);
  if (unit) root.append(unit);
  root.append(arrows);
  return root;
}
