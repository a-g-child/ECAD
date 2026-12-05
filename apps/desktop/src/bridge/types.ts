import type { CablePartReview } from './cable-part-types';
import type { PartReview } from './manufacturer-part-types';
import type { LabelAppearance, LabelReview, LabelScene } from './connection-label-types';
import type { HierarchyReview, HierarchyScene } from './hierarchy-types';
export interface Picture {
  data: string;
  mime: 'image/png' | 'image/jpeg' | 'image/svg+xml';
  fit: 'contain' | 'cover' | 'stretch';
}
export interface PicturePlacement {
  bounds: string[];
  picture: Picture;
}
/** Bridge-v1 read DTOs. Coordinates in the scene are approximate display millimetres only. */
export interface Target {
  kind: string;
  id: string;
}
export interface PhysicalTraceRow {
  mode?: 'physical' | 'continuity';
  relations?: {
    key: string;
    kind: string;
    label: string;
    detail: string;
    participants: PhysicalTraceRow['members'];
  }[];
  project_handle: string;
  revision: Revision;
  seed: Target;
  members: {
    target: Target;
    label: string;
    detail: string;
    locations: { target: Target; sheet: string; label: string }[];
  }[];
}
export interface Revision {
  epoch: string;
  sequence: string;
}
export interface Context {
  symbol_selection?: SymbolTarget | { kind: 'path'; index: number } | null;
  symbol_selections?: SymbolTarget[];
  editor?: Revision | null;
  template_selection?:
    | { kind: 'paper' }
    | { kind: 'cells'; variant: string; table: string; cells: string[]; whole?: boolean }
    | { kind: 'artwork'; variant: string; id: string };
  revision: Revision;
  selection: Target[];
  route_segment?: number | null;
  route_segments?: Record<string, number[]>;
  cable_segments?: Record<string, number[]>;
  view: string | null;
  sheet?: string | null;
  sheet_folder?: string;
  sheet_document?: string | null;
  focus: string;
}
export interface TreeRow {
  target: Target;
  label: string;
  parent: Target | null;
  view: string | null;
}
export type TextFormat = Pick<
  import('../shared/text/font-properties').FontProperties,
  'bold' | 'italic' | 'horizontal' | 'vertical'
>;
export interface SceneRow {
  cable_symbols?: [string, string] | null;
  terminal_unused?: boolean;
  corner_radii?: import('../shared/drawing/rounded-rectangle').CornerRadii;
  rectangle_vertices?: [string, string][];
  route_mode?: 'orthogonal' | 'free';
  route_free_ends?: [boolean, boolean];
  route_cable?: string;
  route_wire_number?: string;
  route_core_mark?: string;
  junction_attached_ends?: number;
  route_junctions?: ({ terminal: string; attached_ends: number } | null)[];
  route_conductor?: string;
  route_terminals?: [string | null, string | null];
  symbol_pin?: SymbolPin;
  symbol?: {
    device?: string;
    mirrored?: [boolean, boolean];
    source?: string;
    strokes: [number, number][][];
    artwork?: SymbolArtwork[];
    leads?: [number, number][][];
    connector?: string | null;
    cable_attachment?: boolean;
    single_contact?: boolean;
    overview_device?: string | null;
    text_colour: string;
  };
  text_format?: TextFormat;
  picture?: PicturePlacement;
  target: Target;
  view: string;
  label: string;
  shape: string;
  points: [number, number][];
  colour: string;
  width: number;
  line_pattern?: LinePattern;
  text_height: number;
  font: string;
}
export interface ActionRow {
  id: string;
  label: string;
  description?: string;
  category?: string;
  search_terms?: string[];
  enabled: boolean;
  reason: string | null;
  shortcuts: string[];
}
export interface DrawingDocumentRow {
  folders: string[];
  id: string;
  is_default: boolean;
  number: string;
  title: string;
  revision: string;
  default_template: string;
  sheets: string[];
}
/** Explicit runtime editor destinations; add real editor kinds alongside their implementation. */
export type EditorTarget =
  | { kind: 'symbol'; session: string }
  | { kind: 'sheet'; project: string; sheet: string }
  | { kind: 'template'; session: string }
  | { kind: 'empty'; project: string };
export interface SymbolTab {
  session: string;
  title: string;
  dirty: boolean;
  save_to: 'library' | 'project';
}
export interface DrawingLocation {
  target: Target;
  sheet: string;
  view: string;
  label: string;
  sheet_number: string;
  sheet_title: string;
  view_name: string;
}
export interface DrawingLocations {
  context: Context;
  label: string;
  candidates: DrawingLocation[];
}
export interface ObjectLink {
  drawing: Target;
  sources: Target[];
  view: string;
}
export interface DesignSearchRow {
  category: 'device' | 'wire' | 'cable' | 'sheet';
  target: { kind: 'object'; target: Target } | { kind: 'sheet'; id: string };
  label: string;
  context: string;
  terms: string[];
}
export interface Snapshot {
  global_labels: import('../net-label-placement').PlacedNetLabel[];
  cable_cores: Record<string, [string, string][]>;
  named_nets: [string, string][];
  can_undo_sheet_deletion: boolean;
  connectors: {
    device: string;
    id: string;
    label: string;
    contacts: [string, string, boolean][];
  }[];
  project_id: string;
  hierarchy_trail: {
    source: { id: string; label: string } | null;
    destination: { id: string; label: string } | null;
  }[];
  design_search?: DesignSearchRow[];
  object_links?: ObjectLink[];
  connection_labels: LabelScene[];
  hierarchy: HierarchyScene[];
  symbol_editor: SymbolEditorRow | null;
  symbol_tab: SymbolTab | null;
  symbol_tabs: SymbolTab[];
  symbol_choices: [string, string][];
  symbol_bodies: SymbolBody[];
  project_handle: string;
  template_tab: { session: string; title: string; dirty: boolean } | null;
  template_editor: TemplateView | null;
  template_choices: SavedTemplateRow[];
  drawing_documents: DrawingDocumentRow[];
  sheets: SheetRow[];
  drawing_lists: DrawingListRow[];
  sheet_frames: FrameRow[];
  bridge_version: 1;
  inspector_pending: Context | null;
  next_input: string;
  revision: Revision;
  name: string;
  path: string | null;
  dirty: boolean;
  views: { id: string; name: string }[];
  objects: TreeRow[];
  scene: SceneRow[];
  actions: ActionRow[];
}
export interface PropertyRow {
  /** Exact integer micrometre strings, converted only for presentation. */
  coordinates?: [string, string][];
  ellipse?: boolean;
  arc?: boolean;
  sampled_fillet?: boolean;
  corner_radii?: import('../shared/drawing/rounded-rectangle').CornerRadii;
  artwork_vertices?: [string, string][];
  choices?: [string, string][];
  axes?: [string | null, string | null];
  scope: string;
  key: string;
  label: string;
  kind: string;
  display: string;
  value: string | null;
  mixed: boolean;
  editable: boolean;
  applicable: number;
  unsupported: number;
  restricted: number;
  origin: string;
  reason: string;
}
export interface MoveRow {
  session: string;
  token: string;
  x: string;
  y: string;
  scene: SceneRow[];
  candidates: number;
  chosen: number | null;
  snap: string | null;
  snap_sources?: Target[];
}
export interface TransformRow {
  session: string;
  token: string;
  x: string;
  y: string;
  operation: string;
  scene: SceneRow[];
  valid: boolean;
  changed: boolean;
}
export interface TextPlacementRow extends MoveRow {
  text: string;
  valid: boolean;
}
export interface PathRow extends MoveRow {
  vertices: [string, string][];
  rubber: SceneRow | null;
  can_add: boolean;
  can_finish: boolean;
}
export type LinePattern = 'solid' | 'dashed' | 'dotted' | 'dash_dot';
export interface CreationAppearance extends LabelAppearance {
  line_pattern?: LinePattern;
}
export interface DrawingDefaults {
  text_creation?: CreationAppearance;
  route_creation?: CreationAppearance;
  line_pattern?: LinePattern;
  text_format?: TextFormat;
  font: string;
  text_height: string;
  stroke_width: string;
  colour: string;
}
export interface MetadataRow {
  key: string;
  label: string;
  value: string;
}
export interface ProfileRow {
  id: string;
  name: string;
  values: Record<string, string>;
}
export interface ProfileCatalog {
  token: string;
  entries: ProfileRow[];
  fields: MetadataRow[];
}
export interface ProfileImport {
  token: string;
  changes: { key: string; label: string; before: string | null; after: string | null }[];
}
export interface SavedTemplateRow {
  family: string;
  publication_number: string | null;
  definition: string;
  revision: string;
  variant: string;
  source: string;
  preview: TemplateVariant | null;
  new_assignments: boolean;
  key: string;
  label: string;
  width: string;
  height: string;
  left: string;
  right: string;
  top: string;
  bottom: string;
}
export interface SheetRow {
  folder: string;
  entries: SheetEntry[];
  inherited_variant: string | null;
  id: string;
  kind: string;
  template: string | null;
  document: string | null;
  number: string;
  title: string;
  width: string;
  height: string;
  left: string;
  right: string;
  top: string;
  bottom: string;
  view: string | null;
  paper_x: string;
  paper_y: string;
  source_x: string;
  source_y: string;
  numerator: string;
  denominator: string;
}
export interface FrameRow {
  sheet: string;
  template: string;
  border: { x: number; y: number; width: number; height: number };
  graphics: TemplateGraphic[];
  cells: {
    picture?: Picture | null;
    key: string;
    caption: string;
    value: string | null;
    bounds: FrameRow['border'];
    text_styles?: TemplateTextStyles;
  }[];
  title_block_too_small: boolean;
  font: string;
  text_height: number;
  stroke_width: number;
  colour: string;
}
export interface TemplateDefaults {
  schematic: string;
  cover: string;
  drawing_list: string;
}
export interface TemplateCatalog {
  saved: SavedTemplateRow[];
  token: string | null;
  library_error: string | null;
  defaults: TemplateDefaults;
  choices: [string, string][];
}
export interface DrawingListRow {
  sheet: string;
  x: number;
  y: number;
  width: number;
  height: number;
  row_height: number;
  capacity: string;
  ordinal: string;
  page_count: string;
  total_entries: string;
  remaining: string;
  rows: { sheet: string; document: string; number: string; title: string }[];
}
export interface SheetPreview {
  token: string;
  sheet: SheetRow;
  frame: FrameRow;
  list: DrawingListRow | null;
  scene: SceneRow[];
}
export interface TemplateAdoptionRow {
  documents: { id: string; label: string; current: SavedTemplateRow; inheritors: string[] }[];
  document_updates: [string, string][];
  review: string;
  token: string | null;
  choices: SavedTemplateRow[];
  library_error: string | null;
  members: {
    document_id: string;
    document: string;
    inherited: boolean;
    current: SavedTemplateRow;
    before: SheetPreview;
  }[];
  updates: SheetPreview[];
  drawing_lists: {
    sheet: string;
    number: string;
    before_capacity: string;
    after_capacity: string;
    remaining: string;
  }[];
}
export interface Reply {
  line_session?: string;
  line_preview?: { token: string; scene: SceneRow[] };
  folder_target?: { document: string; path: string };
  drawing_context?: Context;
  bom?: {
    project_handle: string;
    revision: Snapshot['revision'];
    kind: 'devices' | 'cables';
    rows: {
      target: Target;
      designation: string;
      scope: string;
      manufacturer: string;
      order_code: string;
      source: string;
      status: string;
      details: string[];
    }[];
    quantities: { source: string; manufacturer: string; order_code: string; count: string }[];
  };
  ownership?: {
    token: string;
    action: string;
    root: string;
    label: string;
    source: string;
    message: string;
  };
  subsystem_adoption?: import('./subsystem-adoption-types').SubsystemAdoptionReview;
  cable_parts?: CablePartReview;
  manufacturer_parts?: PartReview;
  connection_labels?: LabelReview;
  hierarchy?: HierarchyReview;
  cables?: CableReviewRow;
  wire_numbering?: WireNumberingRow;
  junction?: JunctionRow;
  terminal_bridges?: TerminalBridgeRow;
  termination?: TerminationRow;
  sheet_entry_pending?: string;
  template_adoption?: TemplateAdoptionRow;
  symbol_adoption?: SymbolAdoptionRow;
  host_sequence?: string;
  host_destination?: Context;
  drawing_actions?: Record<string, boolean> | null;
  wire?: WireRow | null;
  manufacturer_library?: import('./manufacturer-library-types').ManufacturerLibraryData;
  cable_library?: import('./cable-library-types').CableLibraryData;
  cable_preset?: {
    name: string;
    cores: string;
    area_mm2: string;
    core_layout: Record<string, import('../shared/controls/core-cross-section').CorePhysical>;
  };
  symbol_library?: SymbolLibraryData;
  library_selection?: string;
  library_revision_number?: string;
  route_cut?: {
    token: string;
    index: number;
    removed: Target[];
    pieces: SceneRow[];
    notices: string[];
  } | null;
  route_segment?: RouteSegmentRow | null;
  select?: Target[] | null;
  symbol_actions?: Record<string, boolean> | null;
  imported_picture?: { picture: Picture; pixels: [string, string] };
  template_actions?: Record<string, boolean>;
  table_preview?: {
    token: string;
    tables: TemplateTable[];
    snapped: string[];
    graphics: TemplateGraphic[];
  };
  project_templates: TemplateCatalog | null;
  activate_sheet: string | null;
  sheet_templates: SavedTemplateRow[] | null;
  sheet_draft: SheetRow | null;
  sheet_preview: SheetPreview | null;
  profiles: ProfileCatalog | null;
  profile_import: ProfileImport | null;
  metadata: MetadataRow[] | null;
  defaults: DrawingDefaults | null;
  path: PathRow | null;
  annotation: TextPlacementRow | null;
  symbol_placement: TextPlacementRow | null;
  symbol_primitive: {
    line_points: [[string, string], [string, string]] | null;
    line_snap: [string, [string, string]] | null;
    token: string;
    strokes: [string, string][][];
    pins: Record<string, [string, string]>;
    artwork: SymbolArtwork[];
    pin_rows: SymbolPin[];
  } | null;
  transform: TransformRow | null;
  movement: MoveRow | null;
  snapshot: Snapshot | null;
  properties: PropertyRow[] | null;
  report: string[][] | null;
  physical_trace?: PhysicalTraceRow;
  diagnostics?: DiagnosticsRow | null;
  wire_export?: { token: string; filename: string; csv: string | null };
  object_locations?: DrawingLocations;
  object_pick?: { revision: Revision; view: string; sheet: string | null };
  object_navigation?: {
    revision: Revision;
    target: Target;
    sheet: string | null;
    explorer: boolean;
  };
  drawing_action_reasons?: Record<string, string | null>;
  request: string | null;
  message: string | null;
}
export interface WireRow {
  cable?: boolean;
  origin?: [string, string] | null;
  continuing?: boolean;
  join_notices?: string[];
  removed?: Target[];
  route_choices: { id: string; label: string; reason: string | null }[];
  route_existing: boolean;
  selected_conductor: string | null;
  existing_route: string | null;
  connector: WireConnectorRow | null;
  session: string;
  token: string;
  scene: SceneRow[];
  cursor: [string, string];
  valid: boolean;
  message: string;
  matches: { id: string; label: string; route: string | null }[];
}
export type WireJoinInput =
  | { kind: 'free_end'; route: string; end: 'A' | 'B'; position: [string, string] }
  | { kind: 'section'; route: string; segment: number; position: [string, string] };
export interface WireConnectorRow {
  kind?: 'terminal' | 'free_end' | 'section' | 'cable_connector' | 'global_label';
  available?: boolean;
  end?: 'A' | 'B' | null;
  segment?: number | null;
  target: Target;
  position: [string, string];
  label: string;
}
export const keyOf = (target: Target) => `${target.kind}:${target.id}`;
/** Fail closed on incompatible bridge versions rather than rendering an obsolete document. */
export function validateReply(value: unknown): Reply {
  if (!value || typeof value !== 'object') throw new Error('Invalid bridge response');
  const reply = value as Reply;
  if (reply.snapshot) {
    const s = reply.snapshot;
    if (
      s.bridge_version !== 1 ||
      typeof s.project_handle !== 'string' ||
      typeof s.revision?.epoch !== 'string' ||
      typeof s.revision?.sequence !== 'string' ||
      !Array.isArray(s.drawing_documents) ||
      !Array.isArray(s.sheets) ||
      !Array.isArray(s.sheet_frames) ||
      !Array.isArray(s.drawing_lists) ||
      !Array.isArray(s.objects) ||
      !Array.isArray(s.scene) ||
      !Array.isArray(s.actions)
    )
      throw new Error('Incompatible document projection');
    for (const object of [...s.objects, ...s.scene])
      if (
        !(object.target.kind === 'object_label'
          ? /^(?:(?:symbol|anchor):[0-9a-f]{32}|cable:[0-9a-f]{32}:[0-9a-f]{32})$/.test(
              object.target.id,
            )
          : /^[0-9a-f]{32}$/.test(object.target.id))
      )
        throw new Error('Invalid object identity');
    for (const row of s.scene)
      if (row.points.some((p) => p.length !== 2 || !p.every(Number.isFinite)))
        throw new Error('Invalid scene coordinate');
  }
  return reply;
}

export interface TemplateRun {
  kind: 'literal' | 'field';
  value: string;
}
/** The same base attributes serve caption, content and standalone text. */
export type TemplateTextStyle = Required<import('../shared/text/font-properties').FontProperties>;
export interface TemplateCellTextLayout {
  caption_position?: string | null;
  separator?: string | null;
  horizontal?: string | null;
  vertical?: string | null;
}
export interface TemplateTextStyles {
  layout?: TemplateCellTextLayout;
  caption: TemplateTextStyle;
  content: TemplateTextStyle;
}
export interface TemplateCell {
  picture?: Picture | null;
  id: string;
  caption: string;
  bounds: string[];
  contents: TemplateRun[];
  text_styles: TemplateTextStyles;
}
export interface TemplateTable {
  id: string;
  bounds: string[];
  cells: TemplateCell[];
}
export interface TemplateGraphic {
  corner_radii?: import('../shared/drawing/rounded-rectangle').CornerRadii;
  line_pattern?: LinePattern;
  text_format?: TextFormat;
  picture?: Picture;
  id: string;
  kind: 'text' | 'rectangle' | 'ellipse' | 'polyline' | 'picture';
  bounds: string[];
  contents: TemplateRun[];
  points: string[][];
  font: string;
  text_height: string;
  stroke_width: string;
  colour: string;
}
export interface TemplateVariant {
  fields: SheetField[];
  id: string;
  name: string;
  paper: string[];
  content: string[];
  tables: TemplateTable[];
  graphics: TemplateGraphic[];
  text_defaults: TemplateTextStyles;
}
export interface TemplateView {
  revision: Revision;
  definition: string;
  published: string | null;
  selected: string;
  dirty: boolean;
  pending: boolean;
  variants: TemplateVariant[];
  catalog: SavedTemplateRow[];
  catalog_error: string | null;
}

export type SymbolTarget = { kind: 'pin' | 'artwork'; id: string };
export interface SymbolPin {
  id: string;
  label: string;
  position: [string, string];
  facing?: 'right' | 'down' | 'left' | 'up';
  lead_length?: string;
  marker?: 'circle' | 'square' | 'triangle' | 'pill';
  label_offset?: [string, string];
}
export type SymbolShape =
  | { kind: 'path'; points: [string, string][] }
  | { kind: 'ellipse'; a: [string, string]; b: [string, string] }
  | {
      kind: 'text';
      anchor: [string, string];
      content: string;
      font: string;
      height: string;
      colour: number[];
      format: TextFormat;
    };
export interface SymbolArtwork {
  corner_radii?: import('../shared/drawing/rounded-rectangle').CornerRadii;
  line_pattern?: LinePattern;
  id: string;
  shape: SymbolShape;
}
export interface SymbolEditorRow {
  connector_contacts?: number | null;
  snap_points: {
    artwork: string;
    other?: string;
    kind: 'Endpoint' | 'Midpoint' | 'Centre' | 'Quadrant' | 'Intersection';
    position: [string, string];
  }[];
  definition: string;
  issues: {
    field: 'name' | 'artwork' | 'pins' | 'pin_label';
    message: string;
    pin: string | null;
  }[];
  revision: Revision;
  name: string;
  dirty: boolean;
  pins: SymbolPin[];
  artwork: SymbolArtwork[];
  strokes: [string, string][][];
  published: string | null;
}

export interface PinBinding {
  pin: string;
  terminal: string | null;
  number: string | null;
}
export interface SymbolBody {
  connector_contacts?: number | null;
  library?: boolean;
  key: string;
  name: string;
  preset: boolean;
  strokes: [string, string][][];
  pins: SymbolPin[];
  artwork: SymbolArtwork[];
}

export interface RouteSegmentRow {
  cable?: boolean;
  group_count: number;
  vertex: number | null;
  position: [string, string];
  session: string;
  token: string;
  segment: number;
  segments: number;
  horizontal: boolean;
  coordinate: string;
  scene: SceneRow[];
}

export interface LibraryRevision {
  source: 'builtin' | 'library' | 'project';
  definition: string;
  number: string | null;
  recommended: boolean;
  category: string | null;
  description: string;
  tags: string[];
  removed: boolean;
  body: SymbolBody;
}
export interface SymbolLibraryData {
  assignments?: { symbol: string; part: string; label: string; default: boolean }[];
  pending: boolean;
  path: string;
  categories: { id: string; parent: string | null; name: string }[];
  revisions: LibraryRevision[];
}

export interface SymbolAdoptionRow {
  review: string;
  token: string | null;
  choices: { body: SymbolBody; source: string; number: string | null; recommended: boolean }[];
  members: {
    id: string;
    designation: string;
    current: SymbolBody;
    pins: { pin: string; terminal: string; number: string }[];
    terminals: { id: string; number: string }[];
  }[];
  message: string;
  scene: SceneRow[];
  routes: string;
}

export interface DiagnosticsRow {
  revision: Snapshot['revision'];
  counts: {
    unconnected_terminals: string;
    free_ends: string;
    unterminated_conductors: string;
    empty_cables: string;
  };
  drafts: {
    target: Target;
    kind:
      | 'unconnected_terminal'
      | 'free_conductor_end'
      | 'unterminated_conductor'
      | 'empty_cable'
      | 'overview_mismatch';
    free_ends: ('A' | 'B')[];
    cable: Target | null;
    message: string;
    locations: { sheet: string; label: string; target: Target }[];
  }[];
}

export interface SheetField {
  id: string | null;
  label: string;
  kind: 'text' | 'integer' | 'boolean';
  default: string | null;
  required: boolean;
}
export interface SheetEntry {
  definition: string;
  field: string;
  value: string;
}

export interface TerminationRow {
  review: string;
  token: string | null;
  conductor: string;
  endpoints: [string | null, string | null];
  terminals: { id: string; label: string }[];
  proposed_end: string | null;
  proposed_terminal: string | null;
  routes: {
    id: string;
    view: string;
    label: string;
    sheets: string[];
    anchors: [string | null, string | null];
    choices: { id: string; terminal: string; label: string }[];
    before: SceneRow;
    after: SceneRow | null;
    removed: boolean;
  }[];
}

export interface CableStructureRow {
  pairs: { id: string; cores: [string, string] }[];
  shields: { id: string; cores: string[] }[];
  bonds: { id: string; shield: string; end: string; terminal: string }[];
}
export interface CableBodyRow {
  structure: CableStructureRow;
  id: string;
  designation: string;
  endpoints: [string, string];
  conductors: string[];
}
export interface CableReviewRow {
  pinned: string[];
  structure_ids: { pairs: string[]; shields: string[]; bonds: string[] };
  terminals: { id: string; label: string; endpoints: string[] }[];
  new_spares: string[];
  review: string;
  token: string | null;
  new_id: string;
  selected_id: string | null;
  cables: CableBodyRow[];
  endpoints: { id: string; label: string }[];
  conductors: {
    id: string;
    label: string;
    endpoints: [string | null, string | null];
    cable: string | null;
    physical: import('../shared/controls/core-cross-section').CorePhysical;
    routes: string;
  }[];
  changes: { id: string; before: CableBodyRow | null; after: CableBodyRow | null }[];
}

export interface WireNumberingRow {
  review: string;
  token: string | null;
  changed: string;
  rows: {
    conductor: string;
    before: string | null;
    after: string | null;
    preserved: boolean;
    changed: boolean;
  }[];
}

export interface JunctionRow {
  review: string;
  token: string | null;
  device: string;
  terminal: string;
  ends: { conductor: string; end: 'a' | 'b'; label: string; blocked: string | null }[];
  routes: { id: string; conductor: string; view: string; view_label: string }[];
  subsystems: { id: string; label: string }[];
}

export interface TerminalBridgeBodyRow {
  id: string;
  subsystem: string | null;
  terminals: string[];
  pinned: boolean;
}
export interface TerminalBridgeRow {
  review: string;
  token: string | null;
  new_id: string;
  bridges: TerminalBridgeBodyRow[];
  terminals: { id: string; label: string; subsystem: string | null; allowed: boolean }[];
  scopes: { id: string; label: string }[];
  change: { before: TerminalBridgeBodyRow | null; after: TerminalBridgeBodyRow | null } | null;
}
