/** Editors for the appearance copied to newly created annotations and conductor routes. */
import type { CreationAppearance, DrawingDefaults, LinePattern } from './bridge/types';
import { appearanceControl } from './shared/controls/appearance-controls';
import { dimension, readDimension, writeDimension } from './shared/controls/dimensions';
import { FontPalette } from './shared/controls/font-palette';
import { lineStyle } from './shared/controls/line-style';
import { element } from './shared/controls/ui';

export class CreationDefaults {
  readonly category = element('select', 'property-input');
  readonly captions = element('section', 'settings-form');
  readonly wires = element('section', 'settings-form');
  private width = element('input', 'property-input');
  private colour = element('input', 'property-input');
  private pattern = lineStyle(
    undefined,
    () => {},
    () => {},
  );
  private text!: CreationAppearance;
  private route!: CreationAppearance;

  constructor(private shared: HTMLElement) {
    this.category.setAttribute('aria-label', 'Object defaults category');
    for (const [key, name] of [
      ['shared', 'Project drawing appearance'],
      ['captions', 'Captions'],
      ['wires', 'Wires'],
    ]) {
      const option = element('option', '', name);
      option.value = key;
      this.category.append(option);
    }
    this.category.onchange = () => this.showCategory();
    const widthLabel = element('span', '', 'Wire stroke width (µm)');
    const width = element('label', 'settings-field');
    width.append(widthLabel, this.width);
    dimension(this.width, 'Wire stroke width (µm)', widthLabel);
    this.width.placeholder = this.colour.placeholder = 'Use default';
    const colour = element('label', 'settings-field');
    colour.append(
      element('span', '', 'Wire output colour'),
      appearanceControl(this.colour, 'colour'),
    );
    this.colour.setAttribute('aria-label', 'Wire output colour');
    const pattern = element('label', 'settings-field');
    pattern.append(element('span', '', 'Wire line style'), this.pattern);
    this.pattern.setAttribute('aria-label', 'Wire line style');
    this.wires.append(
      element(
        'p',
        'settings-note',
        'Initial appearance for new wire routes. Clear a field to inherit the drawing style.',
      ),
      width,
      colour,
      pattern,
    );
  }
  load(values: DrawingDefaults) {
    this.category.value = 'shared';
    this.text = {
      font: null,
      height: null,
      colour: null,
      bold: null,
      italic: null,
      horizontal: null,
      vertical: null,
      style: null,
      stroke_width: null,
      ...values.text_creation,
    };
    this.route = { style: null, stroke_width: null, ...values.route_creation };
    const palette = new FontPalette(
      [this.text],
      'Caption',
      () => {},
      () => {},
      {
        defaults: ['font', 'height', 'colour', 'bold', 'italic', 'horizontal', 'vertical'],
      },
    );
    this.captions.replaceChildren(
      element('p', 'settings-note', 'Initial formatting for new schematic text annotations.'),
      palette.root,
    );
    writeDimension(this.width, this.route.stroke_width ?? '');
    this.colour.value = this.route.colour ?? '';
    this.colour.dispatchEvent(new Event('input'));
    this.pattern.value = this.route.line_pattern ?? '__inherit';
    this.showCategory();
  }
  values() {
    return {
      text_creation: this.text,
      route_creation: {
        ...this.route,
        colour: this.colour.value || null,
        stroke_width: readDimension(this.width) || null,
        line_pattern:
          this.pattern.value === '__inherit' ? undefined : (this.pattern.value as LinePattern),
      },
    };
  }
  private showCategory() {
    this.shared.hidden = this.category.value !== 'shared';
    this.captions.hidden = this.category.value !== 'captions';
    this.wires.hidden = this.category.value !== 'wires';
  }
}
