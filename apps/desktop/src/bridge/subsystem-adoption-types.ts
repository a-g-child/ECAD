/** Captured electrical revision review; all identities are exact strings. */
export interface SubsystemAdoptionEdit {
  root: string;
  target: string;
}
export interface SubsystemAdoptionReview {
  review: string;
  token: string | null;
  selected_root: string | null;
  occurrences: { id: string; label: string; current: string; local: boolean; choices: string[] }[];
  sources: { key: string; label: string }[];
  draft: SubsystemAdoptionEdit | null;
  changes: { kind: string; id: string; operation: string; before: string[]; after: string[] }[];
  observations: string[];
  summary: string | null;
  error: string | null;
}
