import { attachCanvasTools } from './canvas-tools';
import { activateGridContext, type EditorGridContext } from '../shared/drawing/grid';
/** Shell-owned pane boundaries with retained, editor-owned content and active status. */
import { element } from '../shared/controls/ui';
import type { WorkspacePanes } from './workspace-panes';

interface PaneContent {
  title: string;
  label: string;
  body: HTMLElement;
  header?: HTMLElement;
}
interface EditorSurface {
  grid: EditorGridContext;
  label: string;
  explorer: PaneContent;
  inspector: PaneContent;
  center: HTMLElement;
}
interface EditorStatus {
  selection: string;
  zoom: string;
}

export class EditorSurfaces {
  readonly root = element('section', 'editor-surface');
  private entries = new Map<string, EditorSurface>();
  private statuses = new Map<string, Partial<EditorStatus>>();
  private active = '';
  private explorer = this.pane('explorer', 'project-pane', 'tree');
  private inspector = this.pane('properties', 'inspector-pane', 'inspector');
  private center = element('div', 'editor-center');

  constructor(
    private workspace: HTMLElement,
    panes: WorkspacePanes,
    tabs: HTMLElement,
    private selection: HTMLElement,
    private zoom: HTMLElement,
  ) {
    this.root.setAttribute('role', 'region');
    panes.attach('explorer', this.explorer.root, this.explorer.header);
    panes.attach('properties', this.inspector.root, this.inspector.header);
    this.root.append(this.explorer.root, this.center, tabs, this.inspector.root);
    workspace.append(this.root);
  }

  private pane(kind: string, className: string, focus: string) {
    const root = element('aside', `pane ${className}`);
    root.dataset.focus = focus;
    const header = element('div', 'pane-header');
    const title = element('strong');
    const extras = element('div', 'editor-header');
    const body = element('div', 'editor-slot');
    body.dataset.slot = kind;
    header.append(title, extras);
    root.append(header, body);
    return { root, header, title, extras, body };
  }

  /** Register real editor content once; switching never recreates its controls. */
  register(id: string, surface: EditorSurface) {
    if (this.entries.has(id)) throw new Error(`Editor surface already registered: ${id}`);
    this.entries.set(id, surface);
    this.explorer.body.append(surface.explorer.body);
    this.inspector.body.append(surface.inspector.body);
    this.center.append(surface.center);
    attachCanvasTools(surface.center);
    if (surface.explorer.header) this.explorer.extras.append(surface.explorer.header);
    if (surface.inspector.header) this.inspector.extras.append(surface.inspector.header);
    for (const node of this.nodes(surface)) node.hidden = true;
  }

  activate(id: string) {
    const surface = this.entries.get(id);
    if (!surface) throw new Error(`Unknown editor surface: ${id}`);
    if (this.active !== id) {
      this.active = id;
      activateGridContext(surface.grid);
      this.workspace.dataset.editor = id;
      this.root.setAttribute('aria-label', surface.label);
      for (const [key, entry] of this.entries)
        for (const node of this.nodes(entry)) node.hidden = key !== id;
      for (const [pane, content] of [
        [this.explorer, surface.explorer],
        [this.inspector, surface.inspector],
      ] as const) {
        pane.title.textContent = content.title;
        pane.title.title = content.title;
        pane.root.setAttribute('aria-label', content.label);
      }
    }
    this.renderStatus();
  }

  rectangleControl(tool: 'fillet' | 'chamfer') {
    return this.entries
      .get(this.active)
      ?.inspector.body.querySelector<HTMLElement>(`[data-rectangle-tool="${tool}"]`);
  }

  inspectorTitle(id: string, title: string) {
    const surface = this.entries.get(id);
    if (!surface) return;
    surface.inspector.title = title;
    if (id === this.active) {
      this.inspector.title.textContent = title;
      this.inspector.title.title = title;
    }
  }

  /** Inactive render/resize callbacks can update retained state without changing the footer. */
  status(id: string, status: Partial<EditorStatus>) {
    this.statuses.set(id, { ...this.statuses.get(id), ...status });
    if (id === this.active) this.renderStatus();
  }

  focus() {
    this.entries
      .get(this.active)
      ?.center.querySelector<HTMLElement | SVGSVGElement>('[data-focus="canvas"]')
      ?.focus();
  }

  private renderStatus() {
    const status = this.statuses.get(this.active);
    this.selection.textContent = status?.selection ?? 'No selection';
    this.selection.title = this.selection.textContent;
    this.zoom.textContent = status?.zoom ?? '—';
  }

  private nodes(surface: EditorSurface) {
    return [
      surface.explorer.body,
      surface.explorer.header,
      surface.center,
      surface.inspector.body,
      surface.inspector.header,
    ].filter((node): node is HTMLElement => !!node);
  }
}

/** SVG scene units are displayed millimetres; 100% uses CSS's 96 pixels per inch. */
export function editorZoom(svg: SVGSVGElement) {
  const matrix = svg.getScreenCTM();
  return matrix && svg.getBoundingClientRect().width > 0
    ? `${Math.round((Math.hypot(matrix.a, matrix.b) * 25.4 * 100) / 96)}%`
    : '—';
}
