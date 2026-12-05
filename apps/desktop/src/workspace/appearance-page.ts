/** Live appearance candidates retain the existing versioned preference owner. */
import { element } from '../shared/controls/ui';
import { segmentedChoice } from '../shared/controls/segmented-choice';
import {
  appearancePreferences as store,
  defaultAppearance,
  paletteChoices,
  sheetStyles,
  type SheetStyle,
  type Theme,
  type Palette,
  type Density,
} from './appearance-preferences';
import { preferenceField } from './preference-page';

export class AppearancePage {
  readonly id = 'appearance';
  readonly label = 'Appearance';
  readonly description = 'Interface colours, drawing sheet appearance and spacing.';
  readonly icon = 'appearance' as const;
  readonly keywords =
    'look colours colors drawing sheet paper white sepia beige dark light system compact comfortable density palette charcoal prism logo violet pink blue verdant harbour kiln cobalt tangerine teal tomato vibrant neutral saturated warm cool accent';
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
  private sheet = segmentedChoice<SheetStyle>('Drawing sheet appearance', sheetStyles, () =>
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
        'charcoal prism logo violet pink blue verdant harbour kiln cobalt tangerine teal tomato vibrant neutral saturated warm cool accent colours colors',
      ),
      preferenceField('Theme', this.theme.root, 'light dark system colour color'),
      preferenceField(
        'Drawing sheet',
        this.sheet.root,
        'sheet paper white sepia beige dark drawing colours colors',
      ),
      preferenceField('Density', this.density.root, 'spacing compact comfortable size'),
    );
  }
  get issue() {
    return this.resetPending
      ? 'Reset is pending. Apply replaces saved appearance preferences.'
      : store.issue;
  }
  load() {
    this.sheet.value = store.value.sheet;
    this.theme.value = store.value.theme;
    this.palette.value = store.value.palette;
    this.density.value = store.value.density;
    this.dirty = this.resetPending = false;
  }
  reset() {
    this.sheet.value = defaultAppearance().sheet;
    this.theme.value = defaultAppearance().theme;
    this.palette.value = defaultAppearance().palette;
    this.density.value = defaultAppearance().density;
    this.resetPending = true;
    this.preview();
  }
  private preview() {
    this.dirty = true;
    store.preview({
      sheet: this.sheet.value,
      theme: this.theme.value,
      palette: this.palette.value,
      density: this.density.value,
    });
  }
  apply() {
    if (this.dirty)
      store.apply(
        {
          sheet: this.sheet.value,
          theme: this.theme.value,
          palette: this.palette.value,
          density: this.density.value,
        },
        this.resetPending,
      );
  }
}
