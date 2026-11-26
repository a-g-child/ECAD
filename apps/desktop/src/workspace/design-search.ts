/** Deterministic current-project discovery; labels never replace typed target identities. */
import type { Context, DesignSearchRow, Snapshot } from '../bridge/types';
export interface SearchCapture {
  project: string;
  context: Context;
}
export const designGroups = [
  ['device', 'Devices'],
  ['wire', 'Wires and conductors'],
  ['cable', 'Cables'],
  ['sheet', 'Sheets'],
] as const;
const normalized = (s: string) => s.normalize('NFKC').toLowerCase().trim().replace(/\s+/gu, ' ');
const compare = (a: string, b: string) => (a < b ? -1 : a > b ? 1 : 0);
export const designKey = (row: DesignSearchRow) =>
  row.target.kind === 'sheet'
    ? `sheet:${row.target.id}`
    : `${row.target.target.kind}:${row.target.target.id}`;
export const designId = (row: DesignSearchRow) =>
  row.target.kind === 'sheet' ? row.target.id : row.target.target.id;
/** Include project/editor/selection scope; modal focus changes do not invalidate a captured search. */
export function searchStamp(project: string, context: Context) {
  return JSON.stringify([
    project,
    context.revision,
    context.view,
    context.sheet ?? null,
    context.editor ?? null,
    context.selection,
    context.symbol_selection ?? null,
    context.symbol_selections ?? [],
    context.template_selection ?? null,
  ]);
}
export function currentSearch(
  captured: SearchCapture,
  snapshot: Snapshot | null,
  context: Context,
) {
  return (
    !!snapshot &&
    JSON.stringify(captured.context.revision) === JSON.stringify(snapshot.revision) &&
    searchStamp(captured.project, captured.context) ===
      searchStamp(snapshot.project_handle, context)
  );
}
export function searchDesignObjects(rows: DesignSearchRow[], query: string) {
  const text = normalized(query),
    tokens = text.split(' ').filter(Boolean);
  return rows
    .flatMap((row) => {
      const label = normalized(row.label),
        terms = row.terms.map(normalized);
      const haystack = normalized(
        [row.category, designKey(row), row.label, row.context, ...terms].join(' '),
      );
      if (!tokens.every((token) => haystack.includes(token))) return [];
      const score = !text
        ? 4
        : label === text || terms.includes(text)
          ? 0
          : label.startsWith(text)
            ? 1
            : tokens.every((token) => label.includes(token))
              ? 2
              : 3;
      return [{ row, score }];
    })
    .sort(
      (a, b) =>
        a.score - b.score ||
        compare(normalized(a.row.label), normalized(b.row.label)) ||
        compare(designKey(a.row), designKey(b.row)),
    )
    .map((r) => r.row);
}
/** Within its typed group, the visible ID also distinguishes duplicate names/colliding suffixes. */
export function identitySuffix(row: DesignSearchRow, rows: DesignSearchRow[]) {
  const id = designId(row);
  let length = Math.min(8, id.length);
  while (
    length < id.length &&
    rows.some(
      (other) =>
        other.category === row.category &&
        designKey(other) !== designKey(row) &&
        designId(other).endsWith(id.slice(-length)),
    )
  )
    length = Math.min(id.length, length + 4);
  return id.slice(-length);
}

/** Grouping preserves the strongest match for keyboard activation; empty queries keep type order. */
export function matchingDesignGroups(rows: DesignSearchRow[], query: string) {
  const groups = designGroups.filter(([category]) => rows.some((row) => row.category === category));
  return query.trim()
    ? groups.sort(
        (a, b) =>
          rows.findIndex((row) => row.category === a[0]) -
          rows.findIndex((row) => row.category === b[0]),
      )
    : groups;
}
