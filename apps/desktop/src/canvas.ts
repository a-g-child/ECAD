import { bindLabel } from './global-label-properties';
import { paintGlobalLabels, type PlacedNetLabel } from './net-label-placement';
import { arcOutline } from './shared/drawing/circular-arc';
import { roundedOutline } from './shared/drawing/rounded-rectangle';
import { RouteSegmentGroupSelection } from './editors/sheet/route-segment-group-selection';
import { positionSnapMarker } from './shared/drawing/snap-marker';
import { RoutePreselection } from './editors/sheet/route-preselection';
import { linePattern } from './shared/drawing/line-pattern';
import { sheetEllipse } from './shared/drawing/sheet-ellipse';
import { ellipseHandles } from './shared/drawing/rectangle';
import {
  pickRouteSection,
  paintRouteSection,
  sectionStatus,
  type RouteSection,
} from './editors/sheet/route-section-selection';
import { fitWorkspaceBox, visibleCanvasRect } from './workspace/canvas-viewport';
import { renderConnectionLabel } from './editors/sheet/connection-label-render';
import type { LabelScene } from './bridge/connection-label-types';
import { renderHierarchy } from './editors/sheet/hierarchy-render';
import type { HierarchyScene } from './bridge/hierarchy-types';
import { renderRouteHandles, renderFreeWireEnds } from './editors/sheet/route-handles';
import { junctionCaption, renderTerminalAnchor } from './symbol-pin-render';
import { paintDrawingGrid, observeDrawingGrid } from './shared/drawing/grid';
import { vertexSelection } from './shared/drawing/vertex-selection';
import { vertexHandles } from './shared/drawing/vertex-handles';
import { rectangleHandles } from './shared/drawing/rectangle';
import { renderSymbol } from './symbol-render';
import { editorZoom } from './workspace/editor-surfaces';
import { renderPicture } from './picture-render';
/** SVG view state is transient; scene rendering never writes domain coordinates. */
import type {
  DrawingListRow,
  FrameRow,
  MoveRow,
  PathRow,
  SceneRow,
  SheetRow,
  Snapshot,
  Target,
} from './bridge/types';
import { keyOf } from './bridge/types';
import type { Shell } from './workspace/shell';
import { renderText, reserveTextBounds } from './text';
import { textAppearance, textAnchorBaseline } from './text-appearance';
import { paperBox, renderPaperBackground } from './paper';
import { sheetTransform } from './sheet-transform';
import { CanvasInput, type DragPlacement, type PointerPosition } from './canvas-input';
export class DrawingCanvas {
  private routeHover: RoutePreselection;
  private section: RouteSection | null = null;
  private segmentGroup = new RouteSegmentGroupSelection();
  get routeSegments() {
    return this.segmentGroup.context;
  }
  get cableSegments() {
    return this.segmentGroup.cableContext;
  }
  sectionAllowed: () => boolean = () => true;
  sectionChanged: () => void = () => {};
  get routeSegment() {
    return this.section?.index ?? null;
  }
  clearRouteSection(keepGroup = false) {
    if (!this.section && (keepGroup || !this.segmentGroup.sections.length)) return false;
    if (!keepGroup) this.segmentGroup.sections = [];
    this.section = null;
    this.paintRouteHandles();
    this.shell.surfaces.status('sheet', { selection: `${this.selected.size} selected` });
    this.sectionChanged();
    return true;
  }
  inspectNetLabel: (label: PlacedNetLabel, event?: PointerEvent, rename?: boolean) => void =
    () => {};
  private selectedLabel: string | null = null;
  selectNetLabel(id: string | null) {
    this.selectedLabel = id;
    for (const group of this.shell.svg.querySelectorAll<SVGGElement>('[data-global-label]'))
      group.setAttribute('aria-pressed', String(group.dataset.globalLabel === id));
  }
  netLabelEnabled: () => boolean = () => false;
  freeLabelAt(point: PointerPosition) {
    const x = Number(point.x),
      y = Number(point.y);
    let nearest: string | null = null,
      best = point.tolerance;
    for (const label of this.netLabels) {
      const a = label.attachment;
      if (a.kind !== 'free') continue;
      const distance = Math.hypot(Number(a.x) - x, Number(a.y) - y);
      if (distance < best) {
        best = distance;
        nearest = label.id;
      }
    }
    return nearest;
  }
  private netLabels: PlacedNetLabel[] = [];
  private netNames = new Map<string, string>();
  private connectionLabels: LabelScene[] = [];
  connectionLabelEdit: (id: string) => void = () => {};
  private hierarchy: HierarchyScene | null = null;
  hierarchyFollow: (kind: string, id: string) => void = () => {};
  hierarchyInspect: (scene: HierarchyScene, cable: HierarchyScene['cables'][number]) => void =
    () => {};
  private box = [-15, -45, 145, 90];
  private input: CanvasInput;
  private sheet: SheetRow | null = null;
  private frame: FrameRow | null = null;
  private list: DrawingListRow | null = null;
  navigateSheet: (id: string) => void = () => {};
  rendered: () => void = () => {};
  cameraChanged: () => void = () => {};
  objectContextMenu: (event: MouseEvent, target: Target) => void = () => {};
  setSheet(
    sheet: SheetRow | null,
    frame: FrameRow | null,
    list: DrawingListRow | null,
    hierarchy: HierarchyScene | null = null,
    connectionLabels: LabelScene[] = [],
    netLabels: PlacedNetLabel[] = [],
    netNames: [string, string][] = [],
  ) {
    if (this.sheet?.id !== sheet?.id) this.clearRouteSection();
    this.hierarchy = hierarchy;
    this.connectionLabels = connectionLabels;
    this.netLabels = netLabels;
    this.netNames = new Map(netNames);
    if (sheet && !frame) throw new Error('The active sheet has no resolved frame');
    if (sheet) sheetTransform(sheet); // Validate before installing display state.
    this.sheet = sheet;
    this.frame = frame;
    this.list = list;
    this.shell.svg.style.visibility = sheet ? 'visible' : 'hidden';
  }
  camera() {
    return [...this.box];
  }
  restoreCamera(box: number[]) {
    this.box = [...box];
    this.paintBox();
  }
  startMove: (target: Target, point: PointerPosition) => Promise<DragPlacement | null> = async () =>
    null;
  get gestureActive() {
    return this.input.active;
  }
  cancelGesture() {
    return this.input.cancel();
  }
  private selected = new Set<string>();
  private rows: SceneRow[] = [];
  movement: {
    point: (x: string, y: string, tolerance: number) => void;
    commit: () => void;
  } | null = null;
  /** Preview replacements/removals without changing the authoritative source rows. */
  previewReplacement(rows: SceneRow[], removed: Target[]) {
    this.clearRouteSection();
    const base = this.rows;
    const omitted = new Set(removed.map(keyOf));
    this.rows = base.filter((row) => !omitted.has(keyOf(row.target)));
    this.preview(rows);
    this.rows = base;
  }
  /** Preview a pending annotation height using the same baselines and glyph layout as a committed edit. */
  previewTextHeight(value: string | null) {
    const size = Number(value) / 1000;
    if (!value || !/^\d+$/.test(value) || size <= 0 || Number(value) > 0xffffffff) {
      this.clearPreview();
      return;
    }
    const base = this.rows;
    this.render(
      base.map((row) =>
        row.shape === 'text' && this.selected.has(keyOf(row.target))
          ? { ...row, text_height: size }
          : row,
      ),
    );
    this.rows = base;
  }
  previewPlacement(row: MoveRow) {
    const position: [number, number] = [Number(row.x) / 1000, Number(row.y) / 1000];
    this.preview(
      row.scene,
      row.snap ? { position, kind: row.snap, sources: row.snap_sources } : undefined,
    );
  }
  preview(
    rows: SceneRow[],
    snap?: { position: [number, number]; kind?: string; sources?: Target[] },
  ) {
    this.clearRouteSection(true);
    this.segmentGroup.previewing = true;
    const base = this.rows;
    const patches = new Map(rows.map((r) => [keyOf(r.target), r]));
    const existing = new Set(base.map((r) => keyOf(r.target)));
    this.render([
      ...base.map((r) => patches.get(keyOf(r.target)) ?? r),
      ...rows.filter((r) => !existing.has(keyOf(r.target))),
    ]);
    this.rows = base;
    for (const node of this.shell.svg.querySelectorAll<SVGElement>('[data-object]'))
      node.classList.toggle('move-preview', patches.has(node.dataset.object!));
    if (snap) {
      const keys = new Set(snap.sources?.map(keyOf));
      for (const node of this.shell.svg.querySelectorAll<SVGElement>('g[data-object][tabindex]')) {
        if (keys.has(node.dataset.object!)) node.classList.add('sheet-snap-source');
      }
      const svg = this.shell.svg;
      const marker = document.createElementNS('http://www.w3.org/2000/svg', 'path');
      marker.classList.add('snap-marker');
      if (positionSnapMarker(marker, svg.getScreenCTM(), ...snap.position, snap.kind))
        svg.append(marker);
    }
  }
  pathPreview(row: PathRow) {
    const { rubber, vertices, snap } = row;
    const cursor = [Number(row.x) / 1000, Number(row.y) / 1000];
    this.previewPlacement(row);
    const ns = 'http://www.w3.org/2000/svg';
    if (!snap) {
      const marker = document.createElementNS(ns, 'circle');
      marker.setAttribute('cx', String(cursor[0]));
      marker.setAttribute('cy', String(cursor[1]));
      marker.setAttribute('r', '0.8');
      marker.setAttribute('class', 'path-cursor');
      this.shell.svg.append(marker);
    }
    if (rubber) {
      const line = document.createElementNS(ns, 'polyline');
      for (const [name, value] of Object.entries({
        points: rubber.points.map((p) => p.join(',')).join(' '),
        fill: 'none',
        stroke: rubber.colour,
        'stroke-width': rubber.width,
        ...linePattern(rubber.line_pattern, rubber.width),
        class: 'path-rubber',
      }))
        line.setAttribute(name, String(value));
      this.shell.svg.append(line);
    }
    for (const [x, y] of vertices) {
      const dot = document.createElementNS(ns, 'circle');
      dot.setAttribute('cx', String(Number(x) / 1000));
      dot.setAttribute('cy', String(Number(y) / 1000));
      dot.setAttribute('r', '0.65');
      dot.setAttribute('class', 'path-vertex');
      this.shell.svg.append(dot);
    }
  }
  clearPreview() {
    this.segmentGroup.previewing = false;
    this.render(this.rows);
  }
  constructor(
    private shell: Shell,
    private choose: (target: Target | null, add: boolean) => void,
    selectMany: (targets: Target[], add: boolean) => void,
    private snapshot: () => Snapshot | null,
  ) {
    this.routeHover = new RoutePreselection(shell.svg);
    this.input = new CanvasInput({
      svg: shell.svg,
      canvas: shell.canvas,
      rows: () => this.rows,
      selected: () => this.selected,
      box: () => this.box,
      setBox: (box) => {
        this.box = box;
        this.paintBox();
      },
      choose,
      selectSection: (target, point, add = false) => {
        if (!this.sectionAllowed()) return;
        const row = this.rows.find((row) => keyOf(row.target) === keyOf(target));
        if (!row) return;
        if (add) {
          const next = this.segmentGroup.toggle(
            row,
            [Number(point.x) / 1000, Number(point.y) / 1000],
            point.tolerance / 1000,
          );
          if (!next) return;
          const keys = new Set(next.map((s) => s.route));
          selectMany(
            this.rows.filter((r) => keys.has(keyOf(r.target))).map((r) => r.target),
            false,
          );
          this.section = null;
          this.segmentGroup.sections = next;
          this.paintRouteHandles();
          this.shell.surfaces.status('sheet', {
            selection: next.length
              ? `${next.length} connection segments selected · Drag to nudge together · Alt-click toggles · Escape clears`
              : 'No selection',
          });
          this.sectionChanged();
          return;
        }
        this.segmentGroup.sections = [];
        this.section = pickRouteSection(
          row,
          [Number(point.x) / 1000, Number(point.y) / 1000],
          point.tolerance / 1000,
        );
        this.paintRouteHandles();
        this.shell.surfaces.status('sheet', {
          selection: this.section
            ? sectionStatus(this.section, row, this.snapshot())
            : '1 selected',
        });
        this.sectionChanged();
      },
      selectMany,
      startMove: (target, point) => this.startMove(target, point),
      movement: () => this.movement,
    });
    shell.svg.addEventListener('pointermove', (event) => {
      const hit = (event.target as Element).closest<SVGElement>(
        '.hit-path, [data-route-end], [data-route-vertex], .junction-dot',
      );
      const key = hit?.parentElement?.dataset.object;
      if (
        !key ||
        (!key.startsWith('route:') &&
          !key.startsWith('cable:') &&
          !hit?.classList.contains('junction-dot')) ||
        event.buttons ||
        event.shiftKey ||
        this.input.active ||
        !this.sectionAllowed()
      ) {
        this.routeHover.clear();
        return;
      }
      if (hit && !hit.classList.contains('hit-path')) {
        this.routeHover.showHandle(event, hit);
        return;
      }
      const row = this.rows.find((r) => keyOf(r.target) === key);
      const point = this.pointerPosition(event);
      if (row && point) {
        const target = this.input.routeStrokeTarget(row, point);
        this.routeHover.show(
          event,
          target,
          point,
          this.selected.size === 1 && this.selected.has(keyOf(target.target)),
          this.routeSegment,
        );
      } else this.routeHover.clear();
    });
    shell.svg.addEventListener('contextmenu', (event) => {
      if (this.movement) return;
      const hit = (event.target as Element).closest<SVGElement>('[data-object]');
      const row = this.rows.find((r) => keyOf(r.target) === hit?.dataset.object);
      if (row) {
        event.preventDefault();
        this.objectContextMenu(event, row.target);
      }
    });
    shell.canvas.addEventListener('keydown', (event) => {
      if (event.isComposing || event.repeat || event.altKey || event.ctrlKey || event.metaKey)
        return;
      if (event.key !== 'ContextMenu' && !(event.shiftKey && event.key === 'F10')) return;
      const rows = this.rows.filter((row) => this.selected.has(keyOf(row.target)));
      if (!rows.length || this.movement) return;
      event.preventDefault();
      event.stopPropagation();
      const safe = visibleCanvasRect(shell.svg),
        box = shell.svg.getBoundingClientRect();
      this.objectContextMenu(
        new MouseEvent('contextmenu', {
          clientX: box.x + safe.x + 16,
          clientY: box.y + safe.y + 16,
        }),
        rows[0].target,
      );
    });
    new ResizeObserver(() => this.paintBox()).observe(shell.canvas);
    observeDrawingGrid(() => this.paintGrid());
  }
  straightLineId(key?: string) {
    const row = this.rows.find((r) => keyOf(r.target) === key);
    return row?.target.kind === 'polyline' && row.shape === 'path' && row.points.length === 2
      ? row.target.id
      : null;
  }
  pointerPosition(event: PointerEvent) {
    return this.input.position(event.clientX, event.clientY, event.altKey);
  }
  setSelection(targets: Target[], retainSection = false) {
    this.routeHover.clear();
    this.segmentGroup.reconcile(this.rows, targets, retainSection);
    const section = this.section;
    const row = section ? this.rows.find((r) => keyOf(r.target) === section.route) : null;
    if (
      !retainSection ||
      (section &&
        (targets.length !== 1 ||
          keyOf(targets[0]) !== section.route ||
          row?.points.length !== section.segmentCount + 1 ||
          JSON.stringify(row?.points.slice(section.index, section.index + 2)) !==
            JSON.stringify(section.points)))
    )
      this.clearRouteSection(true);
    this.selected = new Set(targets.map(keyOf));
    const junction =
      targets.length === 1 && targets[0].kind === 'anchor'
        ? this.rows.find((r) => r.shape === 'junction' && this.selected.has(keyOf(r.target)))
        : undefined;
    let selection = targets.length ? `${targets.length} selected` : 'No selection';
    if (this.segmentGroup.sections.length)
      selection = `${this.segmentGroup.sections.length} connection segments selected · Drag to nudge together · Alt-click toggles · Escape clears`;
    else if (this.section) selection = sectionStatus(this.section, row, this.snapshot());
    else if (junction) selection = junctionCaption(junction);
    this.shell.surfaces.status('sheet', { selection });

    const branches = new Set<string>();
    if (junction) {
      const link = this.snapshot()?.object_links?.find(
        (item) => keyOf(item.drawing) === keyOf(junction.target),
      );
      const terminal = link?.sources.find((source) => source.kind === 'terminal');
      if (terminal) {
        for (const r of this.rows) {
          if (r.route_junctions?.some((end) => end?.terminal === terminal.id))
            branches.add(keyOf(r.target));
        }
      }
    }
    for (const node of this.shell.svg.querySelectorAll<SVGElement>('[data-object]')) {
      const key = node.dataset.object!;
      node.classList.toggle('selected', this.selected.has(key));
      node.classList.toggle('junction-branch', branches.has(key));
    }
    this.paintRouteHandles();
  }
  render(rows: SceneRow[], fit = false) {
    this.routeHover.clear();
    this.rows = rows;
    this.shell.svg.replaceChildren();
    const make = <K extends keyof SVGElementTagNameMap>(
      tag: K,
      attrs: Record<string, string | number>,
    ) => {
      const n = document.createElementNS('http://www.w3.org/2000/svg', tag);
      for (const [key, value] of Object.entries(attrs)) n.setAttribute(key, String(value));
      return n;
    };
    if (this.sheet && this.frame) {
      const transform = sheetTransform(this.sheet);
      const paper = make('g', { transform: transform.inverse, class: 'sheet-paper' });
      this.shell.svg.append(paper);
      renderPaperBackground(paper, this.sheet, this.frame, this.list, this.navigateSheet);
    }
    const ownerKey = (row: SceneRow) => {
      const parts = row.target.id.split(':');
      return parts[0] === 'cable' ? `cable:${parts[2]}` : row.target.id;
    };
    const separateLabels = new Set(
      rows.filter((r) => r.target.kind === 'object_label').map(ownerKey),
    );
    const renderedGroups = new Map<string, SVGGElement>();
    const orderedRows = [
      ...rows.filter((r) => r.target.kind !== 'object_label'),
      ...rows.filter((r) => r.target.kind === 'object_label'),
    ];
    for (const row of orderedRows) {
      const group = make('g', { 'data-object': keyOf(row.target), tabindex: -1 });
      group.classList.toggle('object-label', row.target.kind === 'object_label');
      const title = make('title', {});
      title.textContent = row.label;
      group.append(title);
      group.classList.toggle(
        'drafting-vector',
        row.target.kind === 'polyline' || row.shape === 'ellipse',
      );
      group.classList.toggle('rectangle-artwork', !!row.rectangle_vertices);
      if (row.target.kind === 'route' || (row.target.kind === 'cable' && row.cable_symbols))
        group.style.setProperty('--route-section-ink', row.colour);
      if (row.shape === 'picture' && row.picture) {
        const [x, y] = row.points[0],
          [right, bottom] = row.points[1];
        renderPicture(group, row.picture.picture, { x, y, width: right - x, height: bottom - y });
        group.append(
          make('rect', {
            x,
            y,
            width: right - x,
            height: bottom - y,
            fill: 'transparent',
            stroke: 'none',
            'stroke-width': 2,
            'vector-effect': 'non-scaling-stroke',
            class: 'ink picture-bounds',
          }),
        );
      } else if (row.shape === 'symbol' && row.symbol) {
        renderSymbol(group, row, !separateLabels.has(keyOf(row.target)));
      } else if (row.shape === 'ellipse') {
        const ink = sheetEllipse(row);
        ink.classList.add('ink');
        const hit = ink.cloneNode() as SVGEllipseElement;
        hit.setAttribute('class', 'hit-path');
        hit.setAttribute('stroke', 'transparent');
        hit.setAttribute('stroke-width', '12');
        hit.setAttribute('stroke-dasharray', 'none');
        hit.setAttribute('vector-effect', 'non-scaling-stroke');
        group.append(ink, hit);
      } else if (row.shape === 'path' || row.shape === 'arc') {
        const rounded =
          row.shape === 'arc'
            ? arcOutline(row.points)
            : roundedOutline(row.points, row.corner_radii);
        const points = row.points.map((p) => p.join(',')).join(' ');
        group.append(
          make(rounded ? 'path' : 'polyline', {
            ...(rounded ? { d: rounded } : { points }),
            fill: 'none',
            stroke: row.colour,
            'stroke-width': row.width,
            ...linePattern(row.line_pattern, row.width),
            'stroke-linejoin': 'round',
            'stroke-linecap': 'square',
            class: 'ink',
          }),
        );
        group.append(
          make(rounded ? 'path' : 'polyline', {
            ...(rounded ? { d: rounded } : { points }),
            fill: 'none',
            stroke: 'transparent',
            'stroke-width': 12,
            'vector-effect': 'non-scaling-stroke',
            class: 'hit-path',
          }),
        );
        if (row.cable_symbols && !separateLabels.has(keyOf(row.target))) {
          const last = row.points[row.points.length - 1];
          const x = (row.points[0][0] + last[0]) / 2,
            y = (row.points[0][1] + last[1]) / 2 - 2;
          const label = make('text', {
            x,
            y,
            fill: row.colour,
            'font-size': row.text_height,
            'text-anchor': 'middle',
            class: 'cable-caption',
          });
          label.textContent = row.label;
          group.append(label);
        }
      } else if (row.shape === 'anchor' || row.shape === 'junction') {
        renderTerminalAnchor(group, row, !separateLabels.has(keyOf(row.target)));
      } else {
        const [x, y] = row.points[0];
        const appearance = textAppearance(row.text_format, row.font, row.text_height, row.colour);
        const text = make('text', {
          ...appearance.attrs,
          x,
          y: textAnchorBaseline(row.label, y, row.text_height, row.text_format?.vertical),
          'font-size': appearance.size,
          class:
            row.target.kind === 'object_label'
              ? `ink ${row.target.id.startsWith('symbol:') ? 'symbol-designation' : row.target.id.startsWith('anchor:') ? 'anchor-caption' : 'cable-caption'}`
              : 'ink',
        });
        renderText(
          text,
          row.label,
          x,
          textAnchorBaseline(row.label, y, row.text_height, row.text_format?.vertical),
          row.text_height,
        );
        group.append(text);
      }
      if (row.target.kind === 'object_label') {
        const parent = renderedGroups.get(ownerKey(row));
        (parent ?? this.shell.svg).append(group);
      } else this.shell.svg.append(group);
      renderedGroups.set(keyOf(row.target), group);
      if (row.shape === 'text')
        reserveTextBounds(
          group,
          group.querySelector<SVGGraphicsElement>('text.ink')!,
          row.points[0][0],
          row.points[0][1],
          row.text_height,
          row.target.kind === 'object_label' && row.target.id.startsWith('anchor:')
            ? 'caption-bounds'
            : 'text-bounds',
        );
      if (row.shape === 'anchor' && !separateLabels.has(keyOf(row.target)))
        reserveTextBounds(
          group,
          group.querySelector<SVGGraphicsElement>('text.anchor-caption')!,
          row.points[0][0],
          row.points[0][1] + 6,
          2.3,
          'caption-bounds',
        );
    }
    const placement = this.sheet ? sheetTransform(this.sheet) : null;
    const reserved = placement
      ? (this.frame?.cells.map((c) => {
          const [x, y, width, height] = placement.box([
            c.bounds.x,
            c.bounds.y,
            c.bounds.width,
            c.bounds.height,
          ]);
          return { x, y, width, height };
        }) ?? [])
      : [];
    paintGlobalLabels(this.shell.svg, this.netLabels, this.netNames, rows, (g, l, name) => {
      bindLabel(g, l, name, this.inspectNetLabel, this.netLabelEnabled);
      g.setAttribute('aria-pressed', String(l.id === this.selectedLabel));
    });
    for (const label of this.connectionLabels)
      renderConnectionLabel(
        this.shell.svg,
        label,
        () => this.connectionLabelEdit(label.id),
        placement?.bounds,
        reserved,
      );
    if (this.hierarchy)
      renderHierarchy(this.shell.svg, this.hierarchy, this.hierarchyFollow, (c) =>
        this.hierarchyInspect(this.hierarchy!, c),
      );
    this.setSelection(
      [...this.selected].flatMap((key) =>
        rows.filter((r) => keyOf(r.target) === key).map((r) => r.target),
      ),
      true,
    );
    if (fit) this.fit();
    else this.paintBox();
    this.rendered();
  }
  /** Centre a typed diagnostic location without changing source geometry or the zoom. */
  reveal(target: Target) {
    const row = this.rows.find((r) => keyOf(r.target) === keyOf(target));
    if (!row?.points.length) return;
    let left = Infinity,
      right = -Infinity,
      top = Infinity,
      bottom = -Infinity;
    for (const [x, y] of row.points) {
      left = Math.min(left, x);
      right = Math.max(right, x);
      top = Math.min(top, y);
      bottom = Math.max(bottom, y);
    }
    const x = (left + right) / 2,
      y = (top + bottom) / 2;
    this.box = [x - this.box[2] / 2, y - this.box[3] / 2, this.box[2], this.box[3]];
    this.paintBox();
  }
  fit() {
    if (!this.sheet) return;
    const safe = visibleCanvasRect(this.shell.svg);
    const aspect = Math.max(0.1, safe.width / Math.max(1, safe.height));
    this.box = fitWorkspaceBox(
      this.shell.svg,
      sheetTransform(this.sheet).box(paperBox(this.sheet, aspect)),
    );
    this.paintBox();
  }
  private paintGrid() {
    paintDrawingGrid(this.shell.svg, this.sheet?.view ? sheetTransform(this.sheet).bounds : null);
  }
  private paintRouteHandles() {
    const svg = this.shell.svg;
    svg.querySelector('.rectangle-handles, .artwork-vertex-handles')?.remove();
    const path =
      this.selected.size === 1 &&
      this.rows.find((r) => r.target.kind === 'polyline' && this.selected.has(keyOf(r.target)));
    if (path && path.rectangle_vertices) {
      const handles =
        path.shape === 'ellipse'
          ? ellipseHandles(svg, path.rectangle_vertices[0], path.rectangle_vertices[1])
          : rectangleHandles(svg, path.rectangle_vertices, keyOf(path.target));
      handles.dataset.object = keyOf(path.target);
      svg.append(handles);
    } else if (path) {
      const ns = 'http://www.w3.org/2000/svg';
      const handles = document.createElementNS(ns, 'g');
      handles.classList.add('artwork-vertex-handles');
      handles.dataset.object = keyOf(path.target);
      vertexHandles(svg, path.points).forEach((handle, i) => {
        if (path.shape === 'arc') {
          const title = document.createElementNS(ns, 'title');
          title.textContent = ['Start point', 'Radius point', 'End point'][i];
          handle.append(title);
        }
        handle.dataset.artworkVertex = String(i);
        vertexSelection(svg).bind(handle, keyOf(path.target), i);
        handles.append(handle);
      });
      svg.append(handles);
    }
    renderRouteHandles(
      this.shell.svg,
      this.rows,
      this.section || this.segmentGroup.sections.length ? new Set() : this.selected,
      this.box[2],
    );
    paintRouteSection(this.shell.svg, this.section);
    this.segmentGroup.paint(this.shell.svg);
    renderFreeWireEnds(this.shell.svg, this.rows, this.box[2]);
  }
  private paintBox() {
    this.routeHover.clear();
    const bounds = this.shell.svg.getBoundingClientRect();
    if (bounds.width > 0 && bounds.height > 0)
      this.box[3] = (this.box[2] * bounds.height) / bounds.width;
    this.shell.svg.setAttribute('viewBox', this.box.join(' '));
    const snap = this.shell.svg.querySelector<SVGPathElement>('.snap-marker');
    if (snap) {
      const { e: x, f: y } = snap.transform.baseVal.getItem(0).matrix;
      positionSnapMarker(snap, this.shell.svg.getScreenCTM(), x, y, snap.dataset.snapKind);
    }
    this.cameraChanged();
    this.paintGrid();
    this.paintRouteHandles();
    this.shell.surfaces.status('sheet', { zoom: this.sheet ? editorZoom(this.shell.svg) : '—' });
  }
}
