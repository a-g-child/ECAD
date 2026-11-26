/** Pane visibility is a local workspace choice, separate from document and editor history. */
export const layoutKey = 'ecad.workspace-layout.v1';
export const paneLimits = {
  explorer: { min: 200, max: 360, initial: 236 },
  properties: { min: 240, max: 400, initial: 304 },
} as const;
export type Pane = keyof typeof paneLimits;
function validWidth(value: number, pane: Pane) {
  return Number.isInteger(value) && value >= paneLimits[pane].min && value <= paneLimits[pane].max;
}
export interface PaneVisibility {
  explorerWidth: number;
  propertiesWidth: number;
  ribbon: boolean;
  explorer: boolean;
  properties: boolean;
}
export const defaultLayout = (): PaneVisibility => ({
  explorerWidth: paneLimits.explorer.initial,
  propertiesWidth: paneLimits.properties.initial,
  ribbon: false,
  explorer: false,
  properties: false,
});
export class LayoutPreferences {
  collapsed = defaultLayout();
  private baseline = defaultLayout();
  private previewing = false;
  issue = '';
  private storage: Storage | null = null;
  private retained = false;
  constructor(private changed: () => void = () => {}) {
    this.load();
    window.addEventListener('storage', (event) => {
      if (event.key !== layoutKey && event.key !== null) return;
      const candidate = this.collapsed;
      this.load();
      this.collapsed = this.previewing ? candidate : { ...this.baseline };
      this.changed();
    });
  }
  private load() {
    this.baseline = defaultLayout();
    this.retained = false;
    this.issue = '';
    try {
      this.storage = localStorage;
      const raw = this.storage.getItem(layoutKey);
      if (raw === null) {
        if (!this.previewing) this.collapsed = { ...this.baseline };
        return;
      }
      try {
        if (raw.length > 1000) throw new Error();
        const p = JSON.parse(raw);
        if (
          !p ||
          !(
            (p.version === 1 && Object.keys(p).length === 3) ||
            (((p.version === 2 && Object.keys(p).length === 4) ||
              (p.version === 3 &&
                Object.keys(p).length === 6 &&
                validWidth(p.explorerWidth, 'explorer') &&
                validWidth(p.propertiesWidth, 'properties'))) &&
              typeof p.ribbon === 'boolean')
          ) ||
          typeof p.explorer !== 'boolean' ||
          typeof p.properties !== 'boolean'
        )
          throw new Error();
        this.baseline = {
          explorerWidth: p.version === 3 ? p.explorerWidth : paneLimits.explorer.initial,
          propertiesWidth: p.version === 3 ? p.propertiesWidth : paneLimits.properties.initial,
          explorer: p.explorer,
          properties: p.properties,
          ribbon: p.version >= 2 && p.ribbon,
        };
      } catch {
        this.retained = true;
        this.issue =
          'Saved layout is unsupported. Stored data is retained; changes apply for this session. Use Reset workspace layout to replace it.';
      }
    } catch {
      this.storage = null;
      this.issue = 'Workspace layout is available for this session only.';
    }
    if (!this.previewing) this.collapsed = { ...this.baseline };
  }
  get value(): PaneVisibility {
    return { ...this.baseline };
  }
  preview(value: PaneVisibility) {
    this.previewing = true;
    this.collapsed = { ...value };
  }
  cancel() {
    this.previewing = false;
    this.collapsed = { ...this.baseline };
  }
  save(value: PaneVisibility, replaceRetained = false) {
    this.previewing = false;
    this.baseline = { ...value };
    this.collapsed = { ...value };
    if (replaceRetained) this.retained = false;
    if (!this.retained) this.persist();
  }
  reset() {
    this.save(defaultLayout(), true);
  }
  private persist() {
    try {
      if (!this.storage) throw new Error();
      this.storage.setItem(layoutKey, JSON.stringify({ version: 3, ...this.collapsed }));
      this.issue = '';
    } catch {
      this.issue = 'Could not save workspace layout. Changes apply for this session only.';
    }
  }
}
