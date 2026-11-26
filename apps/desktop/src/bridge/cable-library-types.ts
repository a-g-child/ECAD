/** Cable catalogue projections; exact identities/counts stay strings across the bridge. */
export interface CableCategory {
  id: string;
  parent: string | null;
  name: string;
}
export interface CablePhoto {
  data: string;
  mime: string;
  caption: string;
}
export interface CableProperty {
  label: string;
  value: string;
}
export interface CableGroup {
  name: string;
  properties: CableProperty[];
}
export interface LibraryCable {
  key: string;
  definition: string;
  number: string;
  sequence: string;
  recommended: boolean;
  removed: boolean;
  category: string | null;
  description: string;
  tags: string[];
  name: string;
  cores: string;
  layers: import('../editors/cable-construction/model').Layer[];
  core_layout: Record<string, import('../shared/controls/core-cross-section').CorePhysical>;
  manufacturer: string;
  part_number: string;
  reference: string;
  attributes: Record<string, string>;
  groups: CableGroup[];
  properties: CableProperty[];
  photos: { asset: string; caption: string }[];
}
export interface CableLibraryData {
  token: string;
  path: string;
  pending: boolean;
  categories: CableCategory[];
  revisions: LibraryCable[];
  assets: Record<string, { data: string; mime: string }>;
  selected: string | null;
  category_selection: string | null;
}
