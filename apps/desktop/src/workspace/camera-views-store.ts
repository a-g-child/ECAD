/** Personal camera preferences. No project/history writes; unknown schemas and failed writes stay intact. */
export interface SavedCamera {
  scope: string;
  name: string;
  compatibility: string;
  box: number[];
}
export const cameraViewsKey = 'ecad.camera-views.v1';
export function validCamera(box: unknown): box is number[] {
  return (
    Array.isArray(box) &&
    box.length === 4 &&
    box.every((n) => typeof n === 'number' && Number.isFinite(n) && Math.abs(n) <= 1e9) &&
    box[2] >= 1e-6 &&
    box[3] >= 1e-6
  );
}
function keys(value: object, expected: string[]) {
  return Object.keys(value).sort().join(',') === expected.sort().join(',');
}
export class CameraViewsStore {
  constructor(private storage: Pick<Storage, 'getItem' | 'setItem'>) {}
  read(): { entries: SavedCamera[]; issue: string } {
    try {
      return this.decode(this.storage.getItem(cameraViewsKey));
    } catch (e) {
      return { entries: [], issue: `Cannot read named view preferences: ${String(e)}` };
    }
  }
  private decode(raw: string | null): { entries: SavedCamera[]; issue: string } {
    try {
      if (!raw) return { entries: [], issue: '' };
      if (raw.length > 262144) throw new Error('Named view preferences are too large.');
      const data = JSON.parse(raw);
      if (
        !data ||
        typeof data !== 'object' ||
        !keys(data, ['version', 'entries']) ||
        data.version !== 1 ||
        !Array.isArray(data.entries) ||
        data.entries.length > 200
      )
        throw new Error('Unsupported named view preferences.');
      const seen = new Set<string>(),
        counts = new Map<string, number>();
      for (const row of data.entries) {
        if (
          !row ||
          typeof row !== 'object' ||
          !keys(row, ['scope', 'name', 'compatibility', 'box']) ||
          typeof row.scope !== 'string' ||
          !row.scope ||
          row.scope.length > 4096 ||
          typeof row.name !== 'string' ||
          !row.name.trim() ||
          row.name.length > 80 ||
          typeof row.compatibility !== 'string' ||
          row.compatibility.length > 8192 ||
          !validCamera(row.box)
        )
          throw new Error('Invalid named view preferences.');
        const key = JSON.stringify([row.scope, row.name]);
        if (seen.has(key)) throw new Error('Duplicate named view preferences.');
        seen.add(key);
        counts.set(row.scope, (counts.get(row.scope) ?? 0) + 1);
        if (counts.get(row.scope)! > 24) throw new Error('Too many views for one editor.');
      }
      return { entries: data.entries, issue: '' };
    } catch (error) {
      return {
        entries: [],
        issue: `${error instanceof Error ? error.message : String(error)} Stored data is preserved; reset explicitly to replace it.`,
      };
    }
  }
  update(change: (entries: SavedCamera[]) => SavedCamera[]): string {
    const state = this.read();
    if (state.issue) return state.issue;
    try {
      const entries = change(structuredClone(state.entries));
      if (
        entries.length > 200 ||
        entries.some((e) => entries.filter((r) => r.scope === e.scope).length > 24)
      )
        throw new Error('Keep at most 24 views per editor and 200 in total.');
      const encoded = JSON.stringify({ version: 1, entries });
      const checked = this.decode(encoded);
      if (checked.issue) return checked.issue;
      this.storage.setItem(cameraViewsKey, encoded);
      return '';
    } catch (error) {
      return error instanceof Error ? error.message : String(error);
    }
  }
  reset(): string {
    try {
      this.storage.setItem(cameraViewsKey, JSON.stringify({ version: 1, entries: [] }));
      return '';
    } catch (e) {
      return String(e);
    }
  }
}
