/** Compact swatch with exact entry, recent colours and the platform custom picker. */
import { colourPicker } from './colour-picker';
import { element } from './ui';
const palette = [
  '#000000',
  '#ffffff',
  '#4b5563',
  '#2563eb',
  '#008080',
  '#26803b',
  '#f59e0b',
  '#dc2626',
];
let recent: string[] = [];
export function formattingColour(exact: HTMLInputElement, complete: () => void, reset: boolean) {
  const root = element('details', 'font-palette-colour-field');
  root.dataset.propertyComposite = '';
  const label = exact.getAttribute('aria-label')!;
  const trigger = element('summary', 'format-colour-trigger');
  trigger.setAttribute('aria-label', 'Choose ' + label);
  trigger.title = label;
  const chip = element('span', 'format-colour-chip');
  trigger.append(chip, element('span', '', '▾'));
  const panel = element('div', 'format-colour-options');
  const choices = element('div', 'format-colour-swatches');
  const remember = () => {
    if (/^#[0-9a-f]{6}$/i.test(exact.value))
      recent = [
        exact.value.toLowerCase(),
        ...recent.filter((c) => c !== exact.value.toLowerCase()),
      ].slice(0, 6);
  };
  const sync = () => {
    chip.style.backgroundColor = /^#[0-9a-f]{6}$/i.test(exact.value) ? exact.value : 'transparent';
    trigger.title = label + ' · ' + (exact.value || exact.placeholder);
  };
  const choose = (value: string) => {
    exact.value = value;
    exact.dispatchEvent(new Event('input', { bubbles: true }));
    remember();
    root.open = false;
    complete();
  };
  const populate = () => {
    choices.replaceChildren();
    for (const colour of new Set([...palette, ...recent])) {
      const b = element('button', 'format-colour-chip');
      b.type = 'button';
      b.title = colour;
      b.setAttribute('aria-label', colour);
      b.style.backgroundColor = colour;
      b.onclick = () => choose(colour);
      choices.append(b);
    }
  };
  exact.placeholder ||= '#rrggbb or rgb(r, g, b)';
  // Normalize complete RGB input before the owner's ordinary hex field stages the edit.
  exact.addEventListener(
    'input',
    () => {
      const match = /^rgb\(\s*(\d{1,3})\s*,\s*(\d{1,3})\s*,\s*(\d{1,3})\s*\)$/i.exec(
        exact.value.trim(),
      );
      if (match && match.slice(1).every((component) => Number(component) <= 255))
        exact.value =
          '#' +
          match
            .slice(1)
            .map((component) => Number(component).toString(16).padStart(2, '0'))
            .join('');
      sync();
    },
    { capture: true },
  );
  exact.title = 'Enter #rrggbb or rgb(r, g, b)';
  root.addEventListener('focusout', (event) => {
    if (event.relatedTarget instanceof Node && !root.contains(event.relatedTarget))
      root.open = false;
  });
  exact.addEventListener('change', remember);
  root.addEventListener('toggle', () => {
    if (root.open) populate();
  });
  panel.append(
    choices,
    exact,
    colourPicker(exact, () => {
      remember();
      root.open = false;
      complete();
    }),
  );
  if (reset) {
    const b = element('button', 'command-button', 'Use default colour');
    b.type = 'button';
    b.onclick = () => choose('');
    panel.append(b);
  }
  root.append(trigger, panel);
  sync();
  return root;
}
