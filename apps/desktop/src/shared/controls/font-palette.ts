/** Compact font controls over explicit style references; the owner validates and commits edits. */
import type { FontProperties, FontProperty, FontPaletteOptions } from '../text/font-properties';
import { element } from './ui';
import { readDimension } from './dimensions';
import { textEditor } from '../../text';
import { formattingColour } from './formatting-colour';
import { lengthSpinBox } from './numeric-spin-box';
import { fontFamilySelector } from './font-family-selector';
import { segmentedIconSelector } from './segmented-icon-selector';
import type { IconName } from './icons';
type Key = FontProperty;
export class FontPalette {
  readonly root = element('section', 'font-palette');
  constructor(
    private styles: FontProperties[],
    private title: string,
    private changed: (key: Key) => void,
    private complete: () => void,
    private options: FontPaletteOptions = {},
  ) {
    this.root.setAttribute('aria-label', `${title} formatting`);
    this.root.append(element('h4', 'font-palette-heading', `${title} formatting`));
    const familyRow = element('div', 'font-palette-family');
    const family = this.input('font', `${title} font`);
    familyRow.append(fontFamilySelector(family, this.defaultKeys().includes('font')));
    const tools = element('div', 'font-palette-tools');
    if (this.supports('height')) {
      const height = this.input('height', `${title} height (µm)`);
      const size = lengthSpinBox(height, height.getAttribute('aria-label')!, {
        step: 100n,
        precision: 2,
        minimum: 1n,
        maximum: 4294967295n,
      });
      size.classList.add('font-palette-size');
      const heightMark = element('span', 'format-height-mark', 'Aa');
      heightMark.setAttribute('aria-hidden', 'true');
      size.prepend(heightMark);
      tools.append(size);
    }
    if (this.supports('colour'))
      tools.append(
        formattingColour(
          this.input('colour', `${title} colour`),
          this.complete,
          this.defaultKeys().includes('colour'),
        ),
      );
    const alignment = element('div', 'font-palette-alignment');
    if (this.supports('horizontal'))
      alignment.append(
        this.choice('horizontal', 'horizontal alignment', ['left', 'center', 'right']),
      );
    if (this.supports('vertical'))
      alignment.append(this.choice('vertical', 'vertical alignment', ['top', 'middle', 'bottom']));

    const emphasis = element('div', 'format-segments');
    emphasis.setAttribute('role', 'group');
    emphasis.setAttribute('aria-label', `${title} emphasis`);
    for (const [key, glyph] of [
      ['bold', 'B'],
      ['italic', 'I'],
    ] as const)
      if (this.supports(key)) emphasis.append(this.toggle(key, glyph));
    if (emphasis.childElementCount) alignment.append(emphasis);
    this.root.append(familyRow, tools, alignment);
    if (this.defaultKeys().length) this.root.append(this.defaults());
  }
  private supports(key: Key) {
    return !this.options.exclude?.includes(key) && this.styles.some((s) => key in s);
  }
  private defaultKeys() {
    return (this.options.defaults ?? (Object.keys(this.styles[0]) as Key[])).filter((key) =>
      this.supports(key),
    );
  }
  private state(key: Key) {
    const values = this.styles.filter((s) => key in s).map((s) => s[key]);
    return {
      value: values[0],
      mixed: this.options.mixed?.includes(key) || values.some((v) => v !== values[0]),
    };
  }
  private set(key: Key, value: string | boolean | null) {
    for (const style of this.styles) if (key in style) (style as Record<Key, unknown>)[key] = value;
    this.options.mixed = this.options.mixed?.filter((k) => k !== key);
    this.changed(key);
    if (key === 'bold' || key === 'italic') {
      const button = this.root.querySelector<HTMLButtonElement>('.font-' + key);
      if (button) this.updateToggle(key, button);
    }
  }
  private input(key: 'font', name: string): HTMLTextAreaElement;
  private input(key: 'height' | 'colour', name: string): HTMLInputElement;
  private input(key: 'font' | 'height' | 'colour', name: string) {
    const field =
      key === 'font'
        ? textEditor('property-input font-family-value', 1)
        : element('input', 'property-input');
    const state = this.state(key);
    field.value = state.mixed || state.value == null ? '' : String(state.value);
    field.placeholder = state.mixed ? 'Mixed' : this.defaultKeys().includes(key) ? 'Default' : '';
    field.setAttribute('aria-label', this.options.labels?.[key] ?? name);
    this.options.field?.(key, field);
    field.addEventListener('input', () => {
      const value = key === 'height' ? readDimension(field) : field.value;
      this.set(key, value === '' && this.defaultKeys().includes(key) ? null : value);
    });
    return field;
  }
  private toggle(key: 'bold' | 'italic', glyph: string) {
    const button = element('button', `plain font-toggle font-${key}`, glyph);
    button.type = 'button';
    button.setAttribute('aria-label', `${this.title} ${key}`);
    this.updateToggle(key, button);
    button.addEventListener('click', () => {
      const current = this.state(key);
      this.set(key, current.mixed || current.value !== true);
      this.complete();
    });
    return button;
  }
  private updateToggle(key: 'bold' | 'italic', button: HTMLButtonElement) {
    const state = this.state(key);
    button.setAttribute('aria-pressed', state.mixed ? 'mixed' : String(state.value === true));
    button.title = `${this.title} ${key}${state.mixed ? ' · Mixed' : state.value == null ? ' · Default' : ''}`;
  }
  private choice(key: 'horizontal' | 'vertical', name: string, choices: IconName[]) {
    const state = this.state(key);
    return segmentedIconSelector(
      `${this.title} ${name}`,
      choices,
      state.mixed ? 'mixed' : state.value,
      (value) => {
        this.set(key, value);
        this.complete();
      },
    );
  }
  private defaults() {
    const select = element('select', 'property-input font-reset');
    select.setAttribute('aria-label', `Use default ${this.title.toLowerCase()} formatting`);
    select.title = 'Choose a property to use its default; other properties stay unchanged.';
    const prompt = element('option', '', 'Reset formatting…');
    prompt.value = '';
    select.append(prompt);
    for (const [value, label] of [
      ['all', 'All formatting'],
      ['font', 'Font'],
      ['height', 'Height'],
      ['bold', 'Bold'],
      ['italic', 'Italic'],
      ['colour', 'Colour'],
      ['horizontal', 'Horizontal alignment'],
      ['vertical', 'Vertical alignment'],
    ]) {
      if (value !== 'all' && !this.defaultKeys().includes(value as Key)) continue;
      const option = element('option', '', label);
      option.value = value;
      select.append(option);
    }
    select.addEventListener('change', () => {
      if (!select.value) return;
      const keys: Key[] = select.value === 'all' ? this.defaultKeys() : [select.value as Key];
      for (const key of keys) this.set(key, null);
    });
    return select;
  }
}
