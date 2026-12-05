/** Versioned workspace pins; never project data, commands or undo history. */
export const ribbonPinsKey = 'ecad.ribbon-pins.v1';
interface Pins {
  version: 1;
  groups: Record<string, string[]>;
}
function decode(raw: string | null): Pins {
  if (raw === null) return { version: 1, groups: {} };
  if (raw.length > 100_000) throw new Error('Saved ribbon preferences are too large.');
  const p = JSON.parse(raw);
  if (
    !p ||
    p.version !== 1 ||
    Object.keys(p).some((k) => !['version', 'groups'].includes(k)) ||
    !p.groups ||
    typeof p.groups !== 'object' ||
    Array.isArray(p.groups) ||
    Object.keys(p.groups).length > 100
  )
    throw new Error('Saved ribbon preferences have an unsupported format.');
  for (const [group, pins] of Object.entries(p.groups)) {
    if (
      !group.length ||
      group.length > 128 ||
      !Array.isArray(pins) ||
      pins.length > 100 ||
      pins.some((p) => typeof p !== 'string' || !p.length || p.length > 128) ||
      new Set(pins).size !== pins.length
    )
      throw new Error('Saved ribbon preferences contain invalid or duplicate pins.');
  }
  const electrical = p.groups['electrical.connections'] as string[] | undefined;
  if (electrical?.includes('project.nets.edit')) {
    p.groups['electrical.connections'] = [
      ...new Set(
        electrical.map((id) => (id === 'project.nets.edit' ? 'drawing.global_label.place' : id)),
      ),
    ];
  }
  return p;
}
export class RibbonPreferences {
  private value: Pins = { version: 1, groups: {} };
  private storage: Storage | null = null;
  private blocked = false;
  issue = '';
  constructor(private changed: () => void) {
    try {
      this.storage = localStorage;
    } catch {
      this.issue = 'Ribbon preferences are available for this session only.';
    }
    this.load();
    window.addEventListener('storage', (e) => {
      if (e.key !== null && e.key !== ribbonPinsKey) return;
      this.load();
      this.changed();
    });
  }
  private load() {
    if (!this.storage) return;
    try {
      const raw = this.storage.getItem(ribbonPinsKey);
      try {
        this.value = decode(raw);
        this.blocked = false;
        this.issue = '';
      } catch (e) {
        this.value = { version: 1, groups: {} };
        this.blocked = true;
        this.issue = `${e instanceof Error ? e.message : 'Invalid ribbon preferences.'} Stored data has been retained. Reset ribbon preferences to replace it.`;
      }
    } catch {
      this.storage = null;
      this.issue = 'Ribbon preferences are available for this session only.';
    }
  }
  get readOnly() {
    return this.blocked;
  }
  pins(group: string, defaults: readonly string[]): string[] {
    return [...(Object.hasOwn(this.value.groups, group) ? this.value.groups[group] : defaults)];
  }
  save(group: string, pins: string[]) {
    if (this.blocked) return;
    // Install a whole validated candidate, preserving other groups and unknown references.
    try {
      this.value = decode(
        JSON.stringify({ version: 1, groups: { ...this.value.groups, [group]: pins } }),
      );
    } catch (e) {
      this.issue = `${e instanceof Error ? e.message : 'Invalid ribbon preferences.'} Existing preferences were kept.`;
      this.changed();
      return;
    }
    this.persist();
  }
  resetGroup(group: string) {
    if (this.blocked) return;
    const groups = { ...this.value.groups };
    delete groups[group];
    this.value = { version: 1, groups };
    this.persist();
  }
  resetAll() {
    this.blocked = false;
    this.value = { version: 1, groups: {} };
    this.persist();
  }
  private persist() {
    try {
      if (!this.storage) throw new Error('Session only');
      this.storage.setItem(ribbonPinsKey, JSON.stringify(this.value));
      this.issue = '';
    } catch {
      this.issue =
        'Could not save ribbon preferences. Changes remain available for this session only.';
    }
    this.changed();
  }
}
