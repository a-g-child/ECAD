/** Reusable catalogue projection, separate from file storage and project mappings. */
import type { ManufacturerPart } from './manufacturer-part-types';
export interface ManufacturerLibraryData {
  mappings: SymbolPartMap[];
  token: string;
  pending: boolean;
  mapping_pending: boolean;
  parts: ManufacturerPart[];
  project_parts: ManufacturerPart[];
  removed: string[];
  numbers: Record<string, string>;
  details: Record<string, ManufacturerLibraryDetails>;
}

/** Library-only information, independent of checked electrical declarations and project state. */
export interface ManufacturerLibraryDetails {
  record: ManufacturerCatalogueRecord;
  series: string;
  picture: { data: string; mime: string } | null;
}

export interface ManufacturerResource {
  label: string;
  location: string;
}
export interface ManufacturerSupplier {
  name: string;
  part_number: string;
  location: string;
  details: string;
}
export interface ManufacturerConnection {
  id: string;
  reference: string;
  details: string;
}
export interface ManufacturerAssetLink {
  kind: 'symbol' | 'drawing_2d' | 'model_3d';
  label: string;
  location: string;
}
export interface ManufacturerDefaultSymbol {
  definition: string;
  revision: string;
  label: string;
}
export interface ManufacturerCatalogueRecord {
  model: string;
  internal_part_number: string;
  internal_details: string;
  datasheets: ManufacturerResource[];
  suppliers: ManufacturerSupplier[];
  connections: ManufacturerConnection[] | null;
  links: ManufacturerAssetLink[];
  default_symbol: ManufacturerDefaultSymbol | null;
}
export const emptyManufacturerRecord = (): ManufacturerCatalogueRecord => ({
  model: '',
  internal_part_number: '',
  internal_details: '',
  datasheets: [],
  suppliers: [],
  connections: null,
  links: [],
  default_symbol: null,
});

/** Exact structural links; recommendations apply only to new placements. */
export interface SymbolPartMap {
  mode?: 'automatic' | 'custom' | 'selection';
  symbol: string;
  part: string;
  links: { pin: string; connection: string }[];
  current: boolean;
  symbol_default: boolean;
  part_default: boolean;
}
