/** Exact retained authoring values and display-only live label projections. */
import type { FontProperties } from '../shared/text/font-properties';
export interface LabelAppearance extends FontProperties {
  style: string | null;
  stroke_width: string | null;
}
export interface ConnectorProfile {
  key: string;
  name: string;
  source: string;
  reference_face: string;
  contacts: {
    id: string;
    identifier: string;
    position: [string, string];
    radius: string;
    kind: string;
  }[];
  outlines: [string, string][][];
  opposite: { positions: [string, [string, string]][]; outlines: [string, string][][] } | null;
}
export interface ConnectionLabel {
  id: string;
  sheet: string;
  device: string;
  profile: string;
  mapping: [string, string | null][];
  origin: [string, string];
  face: string;
  quarter_turns: string;
  scale_percent: string;
  composition: string;
  appearance: LabelAppearance;
  text_appearance: LabelAppearance;
}
export interface LabelScene {
  id: string;
  sheet: string;
  device: string;
  title: string;
  face: string;
  composition: string;
  origin: [number, number];
  outlines: [number, number][][];
  contacts: {
    id: string;
    identifier: string;
    position: [number, number];
    radius: number;
    kind: string;
    terminal: string;
    connections: string[];
  }[];
  colour: string;
  width: number;
  text_colour: string;
  text_height: number;
  font: string;
  text_format: FontProperties;
}
export interface LabelReview {
  draft: Record<string, unknown> | null;
  review: string;
  token: string | null;
  selected_sheet: string | null;
  selected_device: string | null;
  new_label: string;
  new_device: string;
  new_profile: string;
  contacts: string[];
  sheets: { id: string; label: string }[];
  devices: { id: string; label: string; terminals: { id: string; label: string }[] }[];
  profiles: ConnectorProfile[];
  labels: ConnectionLabel[];
  text_preset: LabelAppearance;
  stroke_preset: LabelAppearance;
  styles: [string, string, string][];
  diagnostics: string[];
  unapplied: [string, string, string][];
  presentation: unknown;
  candidate_profile: ConnectorProfile | null;
  candidate: LabelScene[] | null;
  summary: string | null;
}
