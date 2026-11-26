/** Live appearance candidates retain the existing versioned preference owner. */
import { element } from '../shared/controls/ui';
import { segmentedChoice } from '../shared/controls/segmented-choice';
import {
  appearancePreferences as store,
  defaultAppearance,
  paletteChoices,
  type Theme,
  type Palette,
  type Density,
} from './appearance-preferences';
import { preferenceField } from './preference-page';

export class AppearancePage {
  readonly id = 'appearance';
  readonly label = 'Appearance';
  readonly description = 'Palette, light and dark appearance, and interface spacing.';
  readonly icon = 'appearance' as const;
  readonly keywords =
    'look colours colors light dark system compact comfortable density palette charcoal verdant harbour kiln cobalt tangerine teal tomato vibrant neutral saturated warm cool accent';
  readonly root = element('div', 'settings-form');
  private dirty = false;
  private resetPending = false;
  private theme = segmentedChoice<Theme>(
    'Interface theme',
    [
      { value: 'system', label: 'System' },
      { value: 'light', label: 'Light' },
      { value: 'dark', label: 'Dark' },
    ],
    () => this.preview(),
  );
  private palette = segmentedChoice<Palette>('Interface palette', paletteChoices, () =>
    this.preview(),
  );
  private density = segmentedChoice<Density>(
    'Interface density',
    [
      { value: 'compact', label: 'Compact' },
      { value: 'comfortable', label: 'Comfortable' },
    ],
    () => this.preview(),
  );
  constructor() {
    this.palette.root.classList.add('palette-choice');
    for (const option of this.palette.root.querySelectorAll('.segmented-option')) {
      const input = option.querySelector('input')!;
      option.setAttribute('data-palette', input.value);
      const swatches = element('i', 'palette-swatches');
      swatches.setAttribute('aria-hidden', 'true');
      for (let index = 0; index < 3; index++) swatches.append(element('i'));
      option.querySelector('span')!.prepend(swatches);
    }
    this.root.append(
      preferenceField(
        'Palette',
        this.palette.root,
        'charcoal verdant harbour kiln cobalt tangerine teal tomato vibrant neutral saturated warm cool accent colours colors',
      ),
      preferenceField('Theme', this.theme.root, 'light dark system colour color'),
      preferenceField('Density', this.density.root, 'spacing compact comfortable size'),
      element(
        'p',
        'settings-note',
        'Preview the interface. Drawing colours and exact values stay unchanged.',
      ),
    );
  }
  get issue() {
    return this.resetPending
      ? 'Reset is pending. Apply replaces saved appearance preferences.'
      : store.issue;
  }
  load() {
    this.theme.value = store.value.theme;
    this.palette.value = store.value.palette;
    this.density.value = store.value.density;
    this.dirty = this.resetPending = false;
  }
  reset() {
    this.theme.value = defaultAppearance().theme;
    this.palette.value = defaultAppearance().palette;
    this.density.value = defaultAppearance().density;
    this.resetPending = true;
    this.preview();
  }
  private preview() {
    this.dirty = true;
    store.preview({
      theme: this.theme.value,
      palette: this.palette.value,
      density: this.density.value,
    });
  }
  apply() {
    if (this.dirty)
      store.apply(
        { theme: this.theme.value, palette: this.palette.value, density: this.density.value },
        this.resetPending,
      );
  }
}
