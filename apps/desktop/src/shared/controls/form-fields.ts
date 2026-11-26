/** Shared labelled settings fields and identity-valued choices. */
import { element } from './ui';
export function field(root: HTMLElement, name: string, input: HTMLElement) {
  input.setAttribute('aria-label', name);
  const l = element('label', 'settings-field');
  l.append(element('span', '', name), input);
  root.append(l);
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
