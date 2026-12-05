/** Exact review values and display-only hierarchy scene projections. */
export interface HierarchyLayout {
  sheet: string;
  scope: string | null;
  nodes: { target: string; position: [string, string] }[];
  cables: { cable: string; bends: [string, string][] }[];
  details: { subsystem: string; sheet: string }[];
  continuations: { port: string; position: [string, string]; sheet: string; target_port: string }[];
}
export interface HierarchyReview {
  review: string;
  token: string | null;
  selected_object: import('./types').Target | null;
  selected_sheet: string | null;
  new_subsystem: string;
  new_port: string;
  subsystems: { id: string; label: string; scope: string | null }[];
  devices: { id: string; label: string; scope: string | null }[];
  terminals: { id: string; label: string; scope: string | null }[];
  ports: { id: string; label: string; subsystem: string; terminal: string }[];
  sheets: { id: string; label: string; schematic: boolean }[];
  layouts: HierarchyLayout[];
  candidate: HierarchyLayout[] | null;
  summary: string | null;
  cable_choices: [string, string][];
}
export interface HierarchyScene {
  sheet: string;
  scope: string;
  nodes: {
    key: string;
    label: string;
    position: [number, number];
    ports: { id: string; label: string; terminal: string }[];
    detail: string | null;
  }[];
  cables: {
    class: string;
    id: string;
    label: string;
    ends: [string, string];
    points: [number, number][];
    cores: {
      id: string;
      number: string | null;
      ends: [string, string];
      locations: { sheet: string; route: string; label: string }[];
    }[];
    pairs: number;
    screens: number;
    bonds: number;
  }[];
  markers: { id: string; label: string; position: [number, number]; sheet: string }[];
}
