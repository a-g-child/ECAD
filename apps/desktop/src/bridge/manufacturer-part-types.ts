/** Exact editor values and captured part reviews, separate from project persistence. */
export interface PartInterface {
  family: string;
  keying: string;
  gender: string;
}
export interface PartContact {
  id: string;
  designation: string;
  roles: string[];
  max_voltage_mv: string | null;
  max_current_ma: string | null;
}
export interface ManufacturerPart {
  key: string;
  manufacturer: string;
  order_code: string;
  description: string;
  source: string;
  kind: string;
  interface: PartInterface | null;
  terminals: PartContact[];
}
export interface PartRequirement {
  terminal: string;
  role: string | null;
  voltage_mv: string | null;
  current_ma: string | null;
}
export interface DevicePartState {
  requirements: {
    kind: string | null;
    interface: PartInterface | null;
    terminals: PartRequirement[];
  };
  assignment: {
    selection_only?: boolean;
    part: string;
    terminals: [string, string | null][];
    allow_unverified: boolean;
  } | null;
}
export interface LegacyPartEdit {
  device: string;
  source: ManufacturerPart | null;
  state: DevicePartState;
}
export interface ReferencePartEdit {
  kind: 'reference_mapping';
  device: string;
  symbol: string;
  part: string;
  mode: 'automatic' | 'custom' | 'selection';
  links: { pin: string; connection: string }[];
}
export type PartEdit = LegacyPartEdit | ReferencePartEdit;
export interface PartDevice {
  mapping?: import('./manufacturer-library-types').SymbolPartMap | null;
  symbol?: {
    body: import('./types').SymbolBody;
    terminals: [string, string][];
    selection_only?: boolean;
    connector?: string | null;
  } | null;
  id: string;
  label: string;
  terminals: [string, string][];
  editable: boolean;
  state: DevicePartState;
  status: string;
}
export interface PartReview {
  catalogue_series?: Record<string, string>;
  catalogue_numbers?: Record<string, string>;
  mappings?: import('./manufacturer-library-types').SymbolPartMap[];
  connections: Record<string, { id: string; reference: string }[]>;
  review: string;
  token: string | null;
  new_part: string;
  new_contacts: string[];
  selected_device: string | null;
  devices: PartDevice[];
  parts: ManufacturerPart[];
  catalogue_parts: string[];
  catalogue_records: Record<
    string,
    import('./manufacturer-library-types').ManufacturerCatalogueRecord
  >;
  catalogue_pictures?: Record<string, { data: string; mime: string }>;
  catalogue_warning: string | null;
  draft: PartEdit | null;
  findings: {
    code: string;
    message: string;
    terminal: string | null;
    part_terminal: string | null;
    incompatible: boolean;
  }[];
  summary: string | null;
  error: string | null;
}
