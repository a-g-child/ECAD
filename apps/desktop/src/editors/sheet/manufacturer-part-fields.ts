/** Explicit part declaration fields, with unknown values retained independently. */
import { element } from '../../shared/controls/ui';
import { field, options } from '../../shared/controls/form-fields';
import type { PartInterface } from '../../bridge/manufacturer-part-types';
export { field, options };
export const roles = [
  ['passive', 'Passive'],
  ['signal', 'Signal'],
  ['supply', 'Supply'],
  ['return', 'Return'],
  ['protective_earth', 'Protective earth'],
  ['shield', 'Shield'],
].map(([id, label]) => ({ id, label }));
export const kinds = [
  { id: 'device', label: 'Device' },
  { id: 'connector', label: 'Connector' },
];
export function text(root: HTMLElement, label: string, value = '', changed: () => void = () => {}) {
  const input = element('input', 'property-input');
  input.value = value;
  field(root, label, input);
  input.oninput = changed;
  return input;
}
export function exact(root: HTMLElement, label: string, value: string | null, changed: () => void) {
  const input = text(root, label, value ?? '', changed);
  input.inputMode = 'numeric';
  input.placeholder = 'Unknown';
  return input;
}
export const optional = (input: HTMLInputElement) => (input.value === '' ? null : input.value);
export class PartInterfaceFields {
  readonly root = element('fieldset', 'settings-form');
  private known = element('input');
  private family: HTMLInputElement;
  private keying: HTMLInputElement;
  private gender = element('select', 'property-input');
  constructor(prefix: string, changed: () => void) {
    this.root.append(element('legend', '', `${prefix} connector interface`));
    this.known.type = 'checkbox';
    field(this.root, `${prefix} interface declared`, this.known);
    this.family = text(this.root, `${prefix} interface family`, '', changed);
    this.keying = text(this.root, `${prefix} interface keying`, '', changed);
    options(this.gender, [
      { id: 'pin', label: 'Pin' },
      { id: 'socket', label: 'Socket' },
      { id: 'genderless', label: 'Genderless' },
    ]);
    field(this.root, `${prefix} contact gender`, this.gender);
    this.known.onchange = () => {
      this.show();
      changed();
    };
    this.gender.onchange = changed;
    this.show();
  }
  private show() {
    this.family.required = this.keying.required = this.known.checked;
    for (const c of [this.family, this.keying, this.gender])
      c.parentElement!.hidden = !this.known.checked;
  }
  bind(v: PartInterface | null) {
    this.known.checked = v !== null;
    this.family.value = v?.family ?? '';
    this.keying.value = v?.keying ?? '';
    this.gender.value = v?.gender ?? 'pin';
    this.show();
  }
  value(): PartInterface | null {
    return this.known.checked
      ? { family: this.family.value, keying: this.keying.value, gender: this.gender.value }
      : null;
  }
}
