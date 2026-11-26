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
    part: string;
    terminals: [string, string | null][];
    allow_unverified: boolean;
  } | null;
}
export interface PartEdit {
  device: string;
  source: ManufacturerPart | null;
  state: DevicePartState;
}
export interface PartDevice {
  id: string;
  label: string;
  terminals: [string, string][];
  editable: boolean;
  state: DevicePartState;
  status: string;
}
export interface PartReview {
  review: string;
  token: string | null;
  new_part: string;
  new_contacts: string[];
  selected_device: string | null;
  devices: PartDevice[];
  parts: ManufacturerPart[];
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
