/** Exact cable editor values and captured observations, independent of v30 persistence. */
export interface CableSourceCore {
  id: string;
  designation: string;
  roles: string[];
  max_voltage_mv: string | null;
  max_current_ma: string | null;
  nominal_area_mm2: string | null;
}
export interface CableSourceConstruction {
  pairs: [string, string][];
  screens: string[][];
}
export interface CableSource {
  key: string;
  manufacturer: string;
  order_code: string;
  description: string;
  source: string;
  cores: CableSourceCore[];
  construction: CableSourceConstruction | null;
}
export interface CableCoreRequirement {
  conductor: string;
  role: string | null;
  voltage_mv: string | null;
  current_ma: string | null;
}
export interface CablePartState {
  requirements: CableCoreRequirement[];
  assignment: { part: string; cores: [string, string][]; allow_unverified: boolean } | null;
}
export interface CablePartEdit {
  cable: string;
  source: CableSource | null;
  state: CablePartState;
}
export interface CablePartTarget {
  id: string;
  label: string;
  cores: {
    id: string;
    label: string;
    wire_number: string | null;
    core_mark: string | null;
    colours: string[] | null;
    nominal_area_mm2: string | null;
    end_a: string;
    end_b: string;
    spare: boolean;
  }[];
  construction: string[];
  editable: boolean;
  state: CablePartState;
  status: string;
}
export interface CablePartReview {
  review: string;
  token: string | null;
  new_part: string;
  new_cores: string[];
  selected_cable: string | null;
  cables: CablePartTarget[];
  parts: CableSource[];
  draft: CablePartEdit | null;
  findings: {
    code: string;
    message: string;
    conductor: string | null;
    part_core: string | null;
    incompatible: boolean;
  }[];
  summary: string | null;
  error: string | null;
}
