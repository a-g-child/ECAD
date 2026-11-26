/** Local appearance baseline and transient previews; drawing data is never rewritten. */
export type Theme = 'system' | 'light' | 'dark';
export const paletteChoices = [
  { value: 'charcoal', label: 'Charcoal' },
  { value: 'verdant', label: 'Verdant' },
  { value: 'harbour', label: 'Harbour' },
  { value: 'kiln', label: 'Kiln' },
  { value: 'cobalt', label: 'Cobalt' },
  { value: 'tangerine', label: 'Tangerine' },
  { value: 'teal', label: 'Teal' },
  { value: 'tomato', label: 'Tomato' },
] as const;
export type Palette = (typeof paletteChoices)[number]['value'];
export type Density = 'compact' | 'comfortable';
export interface Appearance {
  theme: Theme;
  palette: Palette;
  density: Density;
}
export const appearanceKey = 'ecad.appearance.v1';
export const defaultAppearance = (): Appearance => ({
  theme: 'system',
  palette: 'charcoal',
  density: 'compact',
});
export class AppearancePreferences {
  private baseline = defaultAppearance();
  private current = defaultAppearance();
  private media = matchMedia('(prefers-color-scheme: dark)');
  private retained = false;
  issue = '';
  constructor() {
    this.load();
    this.preview(this.baseline);
    this.media.addEventListener('change', () => this.preview(this.current));
    window.addEventListener('storage', (event) => {
      if (event.key !== appearanceKey && event.key !== null) return;
      const candidate = this.current;
      const editing = !!document.querySelector('dialog.preferences-dialog[open]');
      this.load();
      this.preview(editing ? candidate : this.baseline);
    });
  }
  private load() {
    this.baseline = defaultAppearance();
    this.retained = false;
    this.issue = '';
    try {
      const raw = localStorage.getItem(appearanceKey);
      if (raw !== null) {
        try {
          if (raw.length > 1000) throw new Error();
          const p = JSON.parse(raw);
          if (
            !p ||
            !(
              (p.version === 1 && Object.keys(p).length === 3) ||
              (p.version === 2 &&
                Object.keys(p).length === 4 &&
                paletteChoices.some((choice) => choice.value === p.palette))
            ) ||
            !['system', 'light', 'dark'].includes(p.theme) ||
            !['compact', 'comfortable'].includes(p.density)
          )
            throw new Error();
          this.baseline = {
            theme: p.theme,
            palette: p.version === 1 ? 'verdant' : p.palette,
            density: p.density,
          };
        } catch {
          this.retained = true;
          this.issue =
            'Unsupported saved appearance is retained. Choices apply for this session. Reset appearance, then Apply to replace it.';
        }
      }
    } catch {
      this.issue = 'Appearance is available for this session only.';
    }
  }
  get value(): Appearance {
    return { ...this.baseline };
  }
  preview(value: Appearance) {
    this.current = { ...value };
    document.documentElement.dataset.theme =
      value.theme === 'system' ? (this.media.matches ? 'dark' : 'light') : value.theme;
    document.documentElement.dataset.palette = value.palette;
    document.documentElement.dataset.density = value.density;
  }
  cancel() {
    this.preview(this.baseline);
  }
  apply(value: Appearance, replaceRetained = false) {
    this.baseline = { ...value };
    this.preview(value);
    if (this.retained && !replaceRetained) return;
    this.retained = false;
    try {
      localStorage.setItem(appearanceKey, JSON.stringify({ version: 2, ...value }));
      this.issue = '';
    } catch {
      this.issue = 'Could not save appearance. Choices apply for this session only.';
    }
  }
}
export const appearancePreferences = new AppearancePreferences();
