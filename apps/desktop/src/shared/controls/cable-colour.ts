/** Cable identification swatches retain their human-readable values in schedules and reports. */
import { element } from './ui';
import './cable-colour.css';

const colours = [
  'Black',
  'DimGrey',
  'Grey',
  'Silver',
  'White',
  'Ivory',
  'SaddleBrown',
  'Brown',
  'Tan',
  'Beige',
  'Gold',
  'Yellow',
  'Orange',
  'DarkOrange',
  'Tomato',
  'Red',
  'Maroon',
  'Pink',
  'Magenta',
  'Violet',
  'Purple',
  'Indigo',
  'Navy',
  'Blue',
  'RoyalBlue',
  'SkyBlue',
  'Cyan',
  'Turquoise',
  'Teal',
  'DarkGreen',
  'Green',
  'LimeGreen',
  'Lime',
  'Olive',
  'YellowGreen',
  'Khaki',
];
const display = (value: string) => value.replace(/([a-z])([A-Z])/g, '$1 $2');
let recent: string[] = [];

export class CableColour {
  readonly root = element('details', 'cable-colour');
  private trigger = element('summary');
  private chip = element('span', 'cable-colour-chip');
  private caption = element('span');
  private grid = element('div', 'cable-colour-grid');
  private custom = element('input');
  private value = '';
  private mixed = false;
  constructor(
    private label: string,
    changed: (v: string) => void,
  ) {
    const select = (value: string) => {
      if (value.startsWith('#')) recent = [value, ...recent.filter((v) => v !== value)].slice(0, 6);
      this.set(value);
      this.root.open = false;
      this.trigger.focus();
      changed(value);
    };
    this.trigger.setAttribute('aria-label', label);
    this.trigger.append(this.chip, this.caption, element('span', '', '▾'));
    const clear = element('button', 'command-button', 'Unspecified');
    clear.type = 'button';
    clear.onclick = () => select('');
    const customLabel = element('label', 'cable-colour-custom');
    this.custom.type = 'color';
    this.custom.setAttribute('aria-label', 'Custom ' + label.toLowerCase());
    this.custom.onchange = () => select(this.custom.value);
    customLabel.append(this.custom, element('span', '', 'Custom…'));
    this.root.append(this.trigger, this.grid, clear, customLabel);
    this.root.ontoggle = () => {
      if (!this.root.open) return;
      this.grid.replaceChildren();
      for (const colour of [...colours, ...recent]) {
        const b = element('button', 'cable-colour-chip');
        b.type = 'button';
        b.title = display(colour);
        b.setAttribute('aria-label', b.title);
        b.setAttribute(
          'aria-pressed',
          String(!this.mixed && colour.toLowerCase() === this.value.toLowerCase()),
        );
        b.style.backgroundColor = colour;
        b.onclick = () => select(colour);
        this.grid.append(b);
      }
    };
    this.root.onkeydown = (e) => {
      if (e.key === 'Escape' && this.root.open) {
        e.preventDefault();
        e.stopPropagation();
        this.root.open = false;
        this.trigger.focus();
      }
    };
    this.set('');
  }
  set(value: string, mixed = false) {
    this.value = value;
    this.mixed = mixed;
    this.root.open = false;
    const text = mixed ? 'Mixed' : display(value) || 'Unspecified';
    this.caption.textContent = text;
    this.trigger.title = this.label + ' · ' + text;
    this.chip.style.backgroundColor =
      !mixed && CSS.supports('color', value) ? value : 'transparent';
    this.custom.value = /^#[\da-f]{6}$/i.test(value) ? value : '#000000';
  }
}
