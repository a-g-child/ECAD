/** Shared labelled settings fields and identity-valued choices. */
import { element } from './ui';
import { dimension } from './dimensions';
export function field(root: HTMLElement, name: string, input: HTMLElement) {
  input.setAttribute('aria-label', name);
  const l = element('label', 'settings-field');
  l.append(element('span', '', name), input);
  root.append(l);
  if (
    (input instanceof HTMLInputElement || input instanceof HTMLTextAreaElement) &&
    input.hasAttribute('data-dimension')
  ) {
    dimension(input, name, l.firstElementChild as HTMLElement);
  }
  return input;
}
export function options(
  input: HTMLSelectElement,
  choices: { id: string; label: string }[],
  value = '',
) {
  input.replaceChildren();
  for (const c of choices) {
    const o = element('option', '', c.label);
    o.value = c.id;
    input.append(o);
  }
  input.value = value;
}

/** Notify after choice controls update their dependent fields, and as text is typed. */
export function onFieldEdit(root: HTMLElement, changed: () => void) {
  const choice = (event: Event) =>
    event.target instanceof Element && event.target.matches('select, input[type="checkbox"]');
  root.addEventListener('input', (event) => {
    if (!choice(event)) changed();
  });
  root.addEventListener('change', (event) => {
    if (choice(event)) changed();
  });
}
