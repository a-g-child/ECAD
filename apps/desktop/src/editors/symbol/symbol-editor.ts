import { paintLineAlignmentGuide } from '../../shared/drawing/alignment-guide';
import { installCanvasNavigation } from '../../shared/drawing/canvas-navigation';
import { fitWorkspaceBox, visibleCanvasRect } from '../../workspace/canvas-viewport';
import { SymbolSaveDialog } from './symbol-save-dialog';
import { renderSymbolNavigator } from './symbol-navigator';
import { symbolValidation, type SymbolIssue } from './symbol-validation';
import { paintDrawingGrid, observeDrawingGrid } from '../../shared/drawing/grid';
import { editorGridPoint, type GridCapture } from '../../shared/drawing/grid-pointer';
import { CapturedActionState } from '../../shared/tools/action-state';
/** Independent definition surface; shared controls, primitives and closed Rust proposals own edits. */
import type { Context, Reply, SceneRow, SymbolEditorRow } from '../../bridge/types';
import type { Shell } from '../../workspace/shell';
import { element } from '../../shared/controls/ui';
import { readDimension } from '../../shared/controls/dimensions';
import { PropertySections } from '../../shared/controls/property-sections';
import { PropertyCompletion } from '../../shared/controls/property-completion';
import { renderSymbolProperties, type SymbolFields } from './symbol-properties';

import { SymbolArtworkSnap } from './symbol-artwork-snap';
import { SymbolCreationTools } from './symbol-creation-tools';
import { PreviewQueue } from '../../shared/tools/preview-queue';
import { send, inputId, errorText } from '../../bridge/transport';
import { SymbolMarquee } from './symbol-marquee';
import { SymbolWiringGuide } from './symbol-wiring-guide';
import { paintSymbolCanvas } from './symbol-canvas';
import { editorZoom } from '../../workspace/editor-surfaces';
import {
  symbolGridContext,
  SymbolGeometry,
  type SymbolSelection,
  selectionKey,
  reconcile,
} from './symbol-geometry';
const ns = 'http://www.w3.org/2000/svg';
type Point = [string, string] & { grid?: GridCapture };
export class SymbolEditor {
  private view: SymbolEditorRow | null = null;
  private sessions = new Map<string, { selected: SymbolSelection[]; viewBox: string }>();
  private actionState: CapturedActionState;
  actionEnabled(id: string, fallback: boolean) {
    if ((id.startsWith('workspace.layout.') || id === 'workspace.appearance') && this.pending)
      return false;
    return this.actionState.enabled(id, fallback);
  }
  private explorer = element('div', 'symbol-tree editor-tree');
  private inspector = element('div', 'symbol-inspector editor-inspector');
  private canvas = element('div', 'symbol-canvas editor-canvas');
  private svg = document.createElementNS(ns, 'svg');
  private wiringGuide = new SymbolWiringGuide(
    () => this.paintGrid(),
    (id) => void this.locatePin(id),
  );
  private displayedPreview?: NonNullable<Reply['symbol_primitive']>;
  private displayedPins: SymbolEditorRow['pins'] = [];
  private sections = new PropertySections();
  private selection: SymbolSelection[] = [];
  private get selected() {
    return this.selection.at(-1) ?? null;
  }
  private set selected(value: SymbolSelection | null) {
    this.selection = value ? [value] : [];
  }
  private created: SymbolSelection[] = [];
  private marquee: SymbolMarquee;
  private artworkSnap: SymbolArtworkSnap;
  private geometry: SymbolGeometry;
  private fields: SymbolFields | null = null;
  private pending = false;
  get pendingFields() {
    return this.pending;
  }
  private uiBusy = false;
  working = false;
  private saveDialog: SymbolSaveDialog | null = null;
  private saveDestination: 'project' | 'library' = 'project';
  private creation: SymbolCreationTools;
  private previews: PreviewQueue<object, Reply>;
  private token: string | null = null;
  private captured: Context | null = null;
  private dragProtected = false;
  private pinLabel: string | null = null;
  get selectionContext() {
    return this.selectionsContext.at(-1) ?? null;
  }
  get selectionsContext(): import('../../bridge/types').SymbolTarget[] {
    return this.selection.map((s) => ({ kind: s.kind === 'pin' ? 'pin' : 'artwork', id: s.id! }));
  }
  get activeRibbonTool() {
    const kind = this.canvas.dataset.tool;
    if (kind === 'pin') return 'symbol.pin.place';
    if (kind === 'arrange') return 'symbol.selection.arrange';
    return kind ? 'symbol.draw.' + kind : this.gestureActive ? null : 'select';
  }
  get active() {
    return this.view !== null;
  }
  get gestureActive() {
    return (
      this.marquee.active ||
      this.creation.active ||
      this.geometry.active ||
      this.saveDialog !== null
    );
  }
  constructor(
    private shell: Shell,
    private context: () => Context,
    private apply: (reply: Reply) => Promise<void>,
    private action: (id: string) => void,
    private changed: () => void,
    private status: (message: string, error?: boolean) => void,
  ) {
    this.actionState = new CapturedActionState(changed, 'symbol_actions', [
      'symbol.pin.remove',
      'drawing.selection.delete',
      'symbol.selection.duplicate',
      'symbol.selection.arrange',
      'symbol.save',
      'symbol.save_as_new',
      'document.save',
      'symbol.library.publish',
    ]);
    const center = element('div', 'drawing-pane');
    this.canvas.id = 'symbol-editor-panel';
    this.canvas.setAttribute('role', 'tabpanel');
    this.canvas.setAttribute('aria-label', 'Symbol definition');
    this.canvas.dataset.focus = 'canvas';
    this.canvas.tabIndex = 0;
    this.svg.classList.add('symbol-preview', 'visual-drawing');
    this.svg.setAttribute('aria-label', 'Symbol body preview');
    this.svg.setAttribute('role', 'img');
    this.svg.setAttribute('viewBox', '-20 -20 80 60');
    installCanvasNavigation(
      this.svg,
      () => this.camera(),
      (box) => {
        this.svg.setAttribute('viewBox', box.join(' '));
        this.paint(this.displayedPreview);
        this.shell.surfaces.status('symbol', { zoom: editorZoom(this.svg) });
      },
      () => !this.active || this.marquee.active || this.geometry.active,
    );
    this.canvas.append(this.svg);
    this.artworkSnap = new SymbolArtworkSnap(this.svg);
    center.append(this.canvas);
    shell.surfaces.register('symbol', {
      grid: symbolGridContext,
      label: 'Symbol definition editor',
      explorer: { title: 'Symbol definition', label: 'Symbol paths and pins', body: this.explorer },
      center,
      inspector: { title: 'Symbol properties', label: 'Symbol properties', body: this.inspector },
    });
    this.previews = new PreviewQueue(
      send,
      (reply) => {
        if (!reply.symbol_primitive) throw new Error('Missing symbol primitive proposal');
        this.token = reply.symbol_primitive.token;
        this.paint(reply.symbol_primitive);
        if (reply.symbol_primitive.line_points)
          this.creation.showLineDimensions(...reply.symbol_primitive.line_points);
        if (reply.symbol_primitive.line_snap)
          this.artworkSnap.show(...reply.symbol_primitive.line_snap);
      },
      (error) => {
        this.token = null;
        this.paint();
        status(errorText(error), true);
      },
    );
    this.creation = new SymbolCreationTools({
      artworkSnap: this.artworkSnap,
      pinGrid: (alt) => this.wiringGuide.pinGrid(alt),
      svg: this.svg,
      model: () => this.view,
      prepare: () => this.commit(),
      begin: () => {
        this.clearGesture();
        this.captured = this.context();
        this.token = null;
      },
      preview: (edit) => {
        this.token = null;
        this.previews.propose({ type: 'symbol_preview', context: this.captured, edit });
      },
      finish: async () => {
        await this.previews.drain();
        if (!this.token) return false;
        const token = this.token;
        this.clearGesture();
        await this.apply(await send({ type: 'commit_symbol_primitive', token, input: inputId() }));
        return true;
      },
      arm: async (kind, message) => {
        this.inspector.inert = true;
        await this.protect();
        this.canvas.dataset.tool = kind;
        this.svg.style.cursor = 'crosshair';
        this.status(message);
        this.focus();
        this.changed();
      },
      cancel: () => this.action('placement.cancel'),
      error: (e) => {
        this.status(errorText(e), true);
        this.action('placement.cancel');
      },
    });
    this.geometry = new SymbolGeometry(this.svg, {
      artworkSnap: this.artworkSnap,
      pinGrid: (alt) => this.wiringGuide.pinGrid(alt),
      model: () => this.view,
      selection: () => this.selection,
      canStart: () =>
        !!this.view &&
        !this.marquee.active &&
        !this.creation.active &&
        !this.uiBusy &&
        !this.working &&
        !this.pending,
      begin: async (selection, add) => {
        await this.select(selection, add, true);
        this.captured = this.context();
        this.token = null;
        this.inspector.inert = true;
        this.focus();
        this.changed();
        return true;
      },
      preview: (edit) => {
        // Selection has no proposal. Protect only actual dragging so a click's
        // network round-trip cannot swallow the next pointerdown.
        if (!this.dragProtected) {
          this.dragProtected = true;
          void this.protect().catch((error) => this.status(errorText(error), true));
        }
        this.token = null;
        this.previews.propose({ type: 'symbol_preview', context: this.captured, edit });
      },
      finish: async (moved) => {
        if (!moved) {
          this.clearGesture();
          return;
        }
        await this.previews.drain();
        if (!this.token) {
          this.action('placement.cancel');
          return;
        }
        const token = this.token;
        this.clearGesture();
        await this.apply(await send({ type: 'commit_symbol_primitive', token, input: inputId() }));
      },
      cancel: () => this.action('placement.cancel'),
      error: (error) => this.status(errorText(error), true),
    });
    this.marquee = new SymbolMarquee(this.svg, {
      ready: () => !!this.view && !this.gestureActive && !this.uiBusy && !this.working,
      focus: () => this.focus(),
      error: (e) => status(errorText(e), true),
      select: async (hits, add) => {
        const session = this.view?.revision.epoch;
        if (!(await this.commit()) || !this.view || this.view.revision.epoch !== session) return;
        const selected = new Map((add ? this.selection : []).map((s) => [selectionKey(s), s]));
        for (const hit of hits) {
          const current = reconcile(this.view, hit);
          if (current) selected.set(selectionKey(current), current);
        }
        this.selection = [...selected.values()];
        this.renderExplorer();
        this.properties();
        this.paint();
        this.publishStatus();
      },
    });
    this.inspector.addEventListener('input', () => {
      if (!this.pending) {
        this.pending = true;
        void this.protect().catch((e) => status(errorText(e), true));
      }
    });
    new PropertyCompletion(
      this.inspector,
      () => this.active,
      () => this.pending,
      () => this.working,
      () => this.commit(),
      () => this.revert(),
      { enterFocus: () => this.canvas.focus() },
    );
    this.canvas.addEventListener('keydown', (event) => {
      if (event.key === 'Escape' && !event.isComposing && this.marquee.active) {
        event.preventDefault();
        event.stopPropagation();
        this.marquee.cancel();
        return;
      }
      if (this.artworkSnap.cycle(event) || this.creation.key(event)) return;
      if (event.key === 'Escape' && !event.isComposing && this.gestureActive) {
        event.preventDefault();
        event.stopPropagation();
        this.action('placement.cancel');
      }
    });
    observeDrawingGrid(() => this.paintGrid());
    new ResizeObserver(() => {
      this.paintGrid();
      this.publishStatus();
    }).observe(this.svg);
  }
  update(view: SymbolEditorRow | null, tabs: { session: string; save_to?: string }[] = []) {
    const previous = this.view?.revision.epoch;
    const next = view?.revision.epoch;
    if (previous && previous !== next)
      this.sessions.set(previous, {
        selected: structuredClone(this.selection),
        viewBox: this.svg.getAttribute('viewBox')!,
      });
    if (previous !== next && next) {
      const state = this.sessions.get(next);
      this.selection = state?.selected ?? [];
      this.svg.setAttribute('viewBox', state?.viewBox ?? '-20 -20 80 60');
    }
    for (const key of this.sessions.keys())
      if (!tabs.some((t) => t.session === key)) this.sessions.delete(key);
    const changed =
      this.view?.revision.epoch !== view?.revision.epoch ||
      this.view?.revision.sequence !== view?.revision.sequence;
    this.created =
      previous === next && view
        ? [
            ...view.pins
              .filter((p) => !this.view?.pins.some((o) => o.id === p.id))
              .map((p) => ({ kind: 'pin' as const, id: p.id })),
            ...view.artwork
              .filter((a) => !this.view?.artwork.some((o) => o.id === a.id))
              .map((a) => reconcile(view, { kind: 'artwork', id: a.id })!),
          ]
        : [];
    if (this.created.length) this.selection = [this.created.at(-1)!];
    this.view = view;
    this.saveDestination =
      tabs.find((t) => t.session === next)?.save_to === 'library' ? 'library' : 'project';
    this.shell.ribbon.setSymbolContext(!!view);
    if (!view) {
      this.clearGesture();
      return;
    }
    this.selection = this.selection
      .map((s) => reconcile(view, s))
      .filter((s): s is SymbolSelection => s !== null);
    // Reconcile selection before clearing gestures: clearing repaints the new body.
    // A deleted last path must never reach vertex decoration under its old index.
    if (changed) {
      this.pending = false;
      this.clearGesture();
    }
    this.paint();
    this.renderExplorer();
    if (!this.pending) this.properties();
    this.publishStatus();
  }
  fit() {
    this.svg
      .querySelectorAll('[data-drawing-grid], [data-wiring-guide]')
      .forEach((node) => node.remove());
    const bounds = this.svg.getBBox();
    const padding = 8;
    this.svg.setAttribute(
      'viewBox',
      fitWorkspaceBox(this.svg, [
        bounds.x - padding,
        bounds.y - padding,
        Math.max(1, bounds.width) + padding * 2,
        Math.max(1, bounds.height) + padding * 2,
      ]).join(' '),
    );
    this.paint();
    this.publishStatus();
  }
  camera() {
    return (this.svg.getAttribute('viewBox') ?? '').split(/\s+/u).map(Number);
  }
  restoreCamera(box: number[]) {
    this.svg.setAttribute('viewBox', box.join(' '));
    this.paint();
    this.publishStatus();
    this.focus();
  }
  focus() {
    this.canvas.focus();
  }
  setBusy(busy: boolean) {
    this.uiBusy = busy;
    this.explorer.inert = busy || this.working || this.gestureActive;
    this.inspector.inert = busy || this.working || this.gestureActive;
  }
  async prepareSwitch() {
    return !this.gestureActive && (await this.commit());
  }
  private protect() {
    return send({
      type: 'symbol_pending',
      context: this.context(),
      pending: this.pending,
      gesture: this.gestureActive,
      input: inputId(),
    });
  }
  private async select(value: SymbolSelection | null, add = false, drag = false) {
    if (!(await this.commit()) || !this.view) return;
    value = value ? reconcile(this.view, value) : null;
    if (!value) this.selection = [];
    else {
      const key = selectionKey(value),
        had = this.selection.some((s) => selectionKey(s) === key);
      if (add)
        this.selection = had
          ? this.selection.filter((s) => selectionKey(s) !== key)
          : [...this.selection, value];
      else if (!drag || !had) this.selection = [value];
    }
    this.renderExplorer();
    this.properties();
    this.paint();
    this.publishStatus();
  }
  async clearSelection() {
    await this.select(null);
  }
  async selectLastPath() {
    if (this.view) await this.select({ kind: 'path', index: this.view.strokes.length - 1 });
  }
  async selectCopies() {
    this.selection = this.created;
    this.renderExplorer();
    this.properties();
    this.paint();
    this.publishStatus();
    this.focus();
  }
  private renderExplorer() {
    if (!this.view) return;
    renderSymbolNavigator(this.explorer, this.view, this.selection, (value, add) => {
      void this.select(value, add);
    });
    this.explorer.prepend(this.wiringGuide.panel);
  }

  private properties() {
    if (this.view) {
      this.fields = renderSymbolProperties(
        this.inspector,
        this.svg,
        this.view,
        this.selection.length === 1 ? this.selected : null,
        this.sections,
        {
          remove: () => void this.removePath(),
          apply: () => void this.commit(),
          revert: () => void this.revert(),
        },
      );
      this.inspector.append(
        symbolValidation(this.view, (issue) => void this.navigateIssue(issue), this.sections),
      );
    }
  }
  async saveAsNew() {
    if (!(await this.commit()) || !this.view) return;
    const captured = this.context();
    this.saveDialog = new SymbolSaveDialog(this.view.name, this.saveDestination, {
      submit: async (name, destination) => {
        await this.apply(
          await send({
            type: 'symbol_edit',
            context: captured,
            edit: { kind: 'save_as_new', name, destination },
            input: inputId(),
          }),
        );
      },
      cancel: () => this.action('placement.cancel'),
    });
    try {
      this.inspector.inert = true;
      await this.protect();
      this.changed();
      this.saveDialog.show();
    } catch (e) {
      this.clearGesture();
      this.status(errorText(e), true);
      this.action('placement.cancel');
    }
  }
  async validate() {
    if (!(await this.commit())) return;
    this.shell.panes.show('properties');
    const panel = this.inspector.querySelector<HTMLElement>('[aria-label="Symbol validation"]');
    // Action dispatch keeps the inspector inert until this effect returns.
    requestAnimationFrame(() => {
      if (!panel?.isConnected) return;
      this.sections.focus(panel.querySelector<HTMLElement>('button') ?? panel);
      panel.scrollIntoView({ block: 'nearest' });
    });
  }
  private async locatePin(id: string) {
    await this.select({ kind: 'pin', id });
    if (this.pending || this.selected?.id !== id) return;
    const pin = this.view?.pins.find((item) => item.id === id);
    const matrix = this.svg.getScreenCTM();
    if (!pin || !matrix) return;
    const point = new DOMPoint(Number(pin.position[0]) / 1000, Number(pin.position[1]) / 1000);
    const screen = point.matrixTransform(matrix);
    const bounds = this.svg.getBoundingClientRect();
    const safe = visibleCanvasRect(this.svg);
    const left = bounds.left + safe.x;
    const top = bounds.top + safe.y;
    if (
      screen.x < left ||
      screen.x > left + safe.width ||
      screen.y < top ||
      screen.y > top + safe.height
    ) {
      const centre = new DOMPoint(left + safe.width / 2, top + safe.height / 2).matrixTransform(
        matrix.inverse(),
      );
      const [x, y, width, height] = this.camera();
      this.restoreCamera([x + point.x - centre.x, y + point.y - centre.y, width, height]);
    }
    this.wiringGuide.panel.querySelector('button')?.focus({ preventScroll: true });
  }
  private async navigateIssue(issue: SymbolIssue) {
    await this.select(issue.pin ? { kind: 'pin', id: issue.pin } : null);
    this.shell.panes.show('properties');
    if (issue.field === 'name') this.sections.focus(this.fields?.name);
    else if (issue.field === 'pin_label') this.sections.focus(this.fields?.label);
    else if (issue.field === 'pins') this.action('symbol.pin.place');
    else {
      this.shell.ribbon.showSymbol();
      this.focus();
      this.status('Choose a drawing tool to add artwork');
    }
  }
  private async commit() {
    if (!this.pending || !this.fields || !this.view) return true;
    if (this.working) return false;
    this.working = true;
    this.inspector.inert = true;
    this.changed();
    const selected = this.selected;
    try {
      const edit = {
        kind: 'properties',
        connection_mode: this.fields.connectionMode?.value,
        contact_count: this.fields.contactCount
          ? Number(this.fields.contactCount.value)
          : undefined,
        name: this.fields.name.value,
        label: this.fields.label?.value ?? null,
        pin: selected?.kind === 'pin' ? selected.id : null,
        position:
          this.fields.x && this.fields.y
            ? [readDimension(this.fields.x), readDimension(this.fields.y)]
            : null,
        path: null,
        artwork: this.fields.artwork?.() ?? null,
        marker: this.fields.marker?.value ?? null,
        label_offset:
          this.fields.labelX && this.fields.labelY
            ? [readDimension(this.fields.labelX), readDimension(this.fields.labelY)]
            : null,
        facing: this.fields.facing?.value ?? null,
        lead_length: this.fields.lead ? readDimension(this.fields.lead) : null,
        points: null,
      };
      await this.apply(
        await send({ type: 'symbol_edit', context: this.context(), edit, input: inputId() }),
      );
      this.pending = false;
      return true;
    } catch (error) {
      this.status(errorText(error), true);
      return false;
    } finally {
      this.working = false;
      this.inspector.inert = this.gestureActive;
      this.changed();
    }
  }
  private async revert() {
    this.pending = false;
    await this.protect();
    this.properties();
    this.publishStatus();
    this.status('Symbol fields reverted');
  }
  private async removePath() {
    if (this.selected?.kind !== 'path' || !(await this.commit())) return;
    try {
      await this.apply(
        await send({
          type: 'symbol_edit',
          context: this.context(),
          edit: { kind: 'remove_path', path: this.selected.index },
          input: inputId(),
        }),
      );
    } catch (error) {
      this.status(errorText(error), true);
    }
  }
  private paintGrid() {
    const b = this.svg.viewBox.baseVal;
    paintDrawingGrid(
      this.svg,
      this.view ? { x: b.x, y: b.y, width: b.width, height: b.height } : null,
      symbolGridContext,
    );
    if (this.view)
      this.wiringGuide.paint(
        this.svg,
        this.displayedPins,
        this.selected?.kind === 'pin' ? this.selected.id : undefined,
      );
  }
  private paint(preview?: NonNullable<Reply['symbol_primitive']>) {
    if (!this.view) return;
    this.displayedPreview = preview;
    this.displayedPins = preview?.pin_rows ?? this.view.pins;
    paintSymbolCanvas(this.svg, this.view, this.selection, this.geometry, preview);
    this.paintGrid();
    if (preview?.line_points && this.canvas.dataset.tool === 'line')
      paintLineAlignmentGuide(this.svg, ...preview.line_points);
    this.artworkSnap.paint();
  }
  async placePins() {
    await this.creation.pins();
  }
  async draw(kind: 'line' | 'rectangle' | 'circle' | 'ellipse' | 'polygon' | 'text' | 'path') {
    await this.creation.draw(kind);
  }
  async arrange() {
    await this.creation.arrange();
  }
  clearGesture() {
    const wasActive = this.gestureActive;
    this.marquee.cancel();
    this.geometry.reset();
    this.dragProtected = false;
    this.creation?.clear();
    this.artworkSnap.clear();
    this.saveDialog?.close();
    this.saveDialog = null;
    this.pinLabel = null;
    delete this.canvas.dataset.tool;
    this.svg.style.cursor = '';
    this.inspector.inert = this.working;
    this.previews?.reset();
    this.token = null;
    this.paint();
    // Reconciliation must not re-enter tab rendering with the previous snapshot.
    if (wasActive) this.changed();
  }
  private publishStatus() {
    if (this.active) this.actionState.refresh(this.context(), this.pending);
    this.shell.surfaces.status('symbol', {
      selection: this.selected
        ? `${this.selection.length} object${this.selection.length === 1 ? '' : 's'} selected`
        : 'Symbol body',
      zoom: editorZoom(this.svg),
    });
  }
}
