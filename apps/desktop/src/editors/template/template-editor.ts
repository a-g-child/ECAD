import type { PictureTarget } from '../../shared/controls/picture-dialog';
/** Template controller supplies retained content to the shared workspace pane slots. */
import { editorZoom } from '../../workspace/editor-surfaces';
import { templatePictureTarget } from './template-picture-target';
import { menuEntry } from '../../workspace/menu-entry';
import { objectActionMenu } from '../../shared/controls/catalogue-item-menu';
import { TemplateNavigator } from './template-navigator';
import { TemplateFieldDraft } from './template-field-draft';
import type {
  Context,
  Reply,
  TemplateView,
  TemplateVariant,
  TemplateTable,
  TemplateCell,
} from '../../bridge/types';
import type { Shell } from '../../workspace/shell';
import { element } from '../../shared/controls/ui';
import { invoke } from '@tauri-apps/api/core';
import { native, nativeClient, send, inputId, errorText } from '../../bridge/transport';
import { templateGridContext, TemplatePreview } from '../../template-preview';
import {
  selectedTable,
  reconcileSelection,
  selectionAt,
  type TemplateSelection,
} from './template-selection';
import { TemplateActionState } from './template-action-state';
import { PropertyCompletion } from '../../shared/controls/property-completion';
import { TemplateProperties } from './template-properties';
import { TemplateTableTools } from '../../template-table-tools';
import { TemplateArtworkInteraction } from '../../template-artwork-interaction';
import { TemplateTableInteraction } from '../../template-table-interaction';
export class TemplateEditor {
  private objectMenu = objectActionMenu('Template object actions');
  private navigator: TemplateNavigator;
  private fields: TemplateFieldDraft;
  private inspectorContent = element('div', 'editor-content');
  private note = element('div', 'settings-error');
  private canvas = element('div', 'template-canvas');
  private form: TemplateProperties;
  private preview: TemplatePreview;
  private interaction: TemplateTableInteraction;
  private artworkInteraction: TemplateArtworkInteraction;
  private selected: TemplateSelection = { kind: 'paper' };
  private get selectedCells() {
    return selectedTable(this.variant, this.selected)?.cells ?? [];
  }
  private get selection() {
    const found = selectedTable(this.variant, this.selected);
    return found ? { table: found.table, cell: found.cells[0] } : null;
  }
  get activeRibbonTool() {
    return (
      this.artworkInteraction?.actionId ??
      (this.gestureActive || this.tableActive ? null : 'select')
    );
  }
  get gestureActive() {
    return (this.interaction?.active ?? false) || (this.artworkInteraction?.active ?? false);
  }
  gestureKey(event: KeyboardEvent) {
    return this.artworkInteraction.key(event);
  }
  cancelGesture() {
    return this.artworkInteraction.active
      ? this.artworkInteraction.cancel()
      : this.interaction.cancel();
  }
  private tableTools: TemplateTableTools;
  get tableActive() {
    return this.tableTools?.active ?? false;
  }
  private model: TemplateView | null = null;
  private visible = false;
  private variant: TemplateVariant | null = null;

  private completion: PropertyCompletion;
  private selectionRequest = 0;
  private actionState: TemplateActionState;
  get selectionContext(): Context['template_selection'] {
    if (!this.variant || this.selected.kind === 'paper' || this.selected.kind === 'artwork-catalog')
      return { kind: 'paper' };
    if (this.selected.kind === 'cells')
      return {
        kind: 'cells',
        table: this.selected.table,
        cells: this.selected.cells,
        whole: this.selected.whole,
        variant: this.variant.id,
      };
    return { ...this.selected, variant: this.variant.id };
  }
  actionEnabled(id: string, fallback: boolean) {
    if (
      (id.startsWith('workspace.panes.') ||
        id.startsWith('workspace.layout.') ||
        id === 'workspace.appearance') &&
      this.fields.pending
    )
      return false;
    return this.actionState.enabled(id, fallback);
  }
  private refreshActions() {
    if (this.active) this.actionState.refresh(this.context(), this.fields.pending);
  }

  private operating = false;
  private uiBusy = false;
  get active() {
    return this.visible;
  }
  get working() {
    return this.operating || this.fields.working || this.tableActive || this.gestureActive;
  }
  get pending() {
    return this.fields.pending;
  }
  constructor(
    private shell: Shell,
    private context: () => Context,
    private apply: (r: Reply) => Promise<void>,
    private status: (s: string, error?: boolean) => void,
    private action: (id: string, captured?: Context) => void,
    private controls: () => void,
  ) {
    this.actionState = new TemplateActionState(controls);
    this.tableTools = new TemplateTableTools(shell.app, apply, controls);
    this.canvas.id = 'template-editor-panel';
    this.canvas.setAttribute('role', 'tabpanel');
    this.navigator = new TemplateNavigator({
      operation: (id, key) => void this.work(() => this.operation(id, key)),
      browse: () => void this.work(() => this.focusLibrary()),
      save: () =>
        void this.work(async () => {
          await this.commitProperties();
          await this.operation('document.save');
        }),
      paper: () => {
        if (this.clearSelection()) this.focusProperties();
      },
      table: (table) => this.selectWholeTable(table),
      cell: (table, cell) => this.select(table, cell),
      artwork: (id) => {
        if (!this.fields.pending && !this.working && !this.uiBusy) this.selectArtwork(id, true);
      },
      menu: (event) => this.openObjectMenu(event),
    });
    const left = this.navigator.root;
    const center = element('section', 'template-center');
    center.append(this.canvas);
    const right = this.inspectorContent;
    this.preview = new TemplatePreview((event) => this.openObjectMenu(event));
    this.form = new TemplateProperties(
      this.preview.svg,
      () => this.changed(),
      () => void this.work(() => this.commitProperties()),
    );
    this.fields = new TemplateFieldDraft({
      active: () => this.active,
      context,
      proposal: () => this.form.proposal(),
      name: () => this.variant?.name ?? 'Template',
      apply,
      status,
      changed: () => {
        this.refreshActions();
        this.controls();
      },
    });
    this.completion = new PropertyCompletion(
      this.form.root,
      () => this.selected.kind !== 'artwork-catalog',
      () => this.fields.pending,
      () => this.operating || this.fields.working || this.uiBusy,
      () => this.finishFields(),
      () => this.work(() => this.operation('template.properties.revert')),
    );
    shell.surfaces.root.addEventListener(
      'pointerdown',
      (e) => {
        if (this.active) this.transferSelection(e);
      },
      true,
    );
    const buttons = element('div', 'template-property-actions');
    for (const [name, id] of [
      ['Apply properties', 'template.properties.apply'],
      ['Revert fields', 'template.properties.revert'],
    ]) {
      const b = element('button', 'plain', name);
      b.addEventListener(
        'click',
        () =>
          void this.work(() =>
            id.endsWith('apply') ? this.commitProperties() : this.operation(id),
          ),
      );
      buttons.append(b);
    }
    this.note.setAttribute('role', 'alert');
    right.append(this.form.root, this.note, buttons);
    this.interaction = new TemplateTableInteraction(
      this.preview,
      context,
      apply,
      (table, cells) => this.selectGroup(table, cells),
      () =>
        !this.uiBusy &&
        !this.operating &&
        !this.fields.pending &&
        !this.tableActive &&
        !this.artworkInteraction?.active,
      controls,
      status,
      () => {
        const selected = structuredClone(this.selected);
        return () => {
          if (!this.variant) return;
          this.selected = reconcileSelection(this.variant, selected);
          this.interaction.update(this.variant, selectedTable(this.variant, this.selected));
          this.renderProperties();
          this.paintSelection();
        };
      },
    );
    this.artworkInteraction = new TemplateArtworkInteraction(
      this.preview,
      context,
      apply,
      () =>
        !this.uiBusy &&
        !this.operating &&
        !this.fields.pending &&
        !this.tableActive &&
        !this.interaction.active,
      controls,
      status,
      (id, focus) => this.selectArtwork(id, focus),
      () => (this.selected.kind === 'artwork' ? this.selected.id : null),
    );
    this.preview.onRender = () => {
      this.interaction.paint();
      this.paintSelection();
    };
    this.preview.svg.addEventListener('pointerdown', (e) => {
      if (
        e.button === 0 &&
        !this.gestureActive &&
        !(e.target as Element).closest(
          '.frame-cell,.table-handles,[data-template-graphic],[data-template-grips]',
        )
      )
        this.clearSelection();
    });
    this.preview.svg.addEventListener('keydown', (e) => {
      if (e.key === 'Escape' && !e.isComposing && !this.gestureActive && this.clearSelection()) {
        e.preventDefault();
        e.stopPropagation();
      }
    });
    this.canvas.append(this.preview.svg, this.objectMenu.menu);
    shell.surfaces.register('template', {
      grid: templateGridContext,
      label: 'Drawing template editor',
      explorer: { title: 'Drawing templates', label: 'Template library', body: left },
      center,
      inspector: { title: 'Template properties', label: 'Template properties', body: right },
    });
    new ResizeObserver(() => this.publishStatus()).observe(this.preview.svg);
  }
  private openObjectMenu(event: MouseEvent) {
    event.preventDefault();
    if (this.fields.pending || this.working || this.uiBusy) return;
    const captured = structuredClone(this.context());
    const commands = [['Properties', 'selection.properties']];
    if (this.selected.kind === 'artwork') {
      commands.push(
        ['Move artwork', 'template.artwork.move'],
        ['Delete artwork', 'drawing.selection.delete'],
      );
    } else if (this.selected.kind === 'cells') {
      commands.push(
        ['Table layout', 'template.table.layout'],
        ['Split cell', 'template.cell.split'],
        ['Merge cells', 'template.cells.merge'],
      );
      if (this.selected.whole) commands.push(['Delete table', 'drawing.selection.delete']);
    }
    this.objectMenu.menu.replaceChildren(
      ...commands.map(([label, id]) => {
        const button = menuEntry(label, id);
        button.onclick = () => {
          this.objectMenu.menu.close();
          this.action(id, captured);
        };
        return button;
      }),
    );
    this.focus();
    this.controls();
    this.objectMenu.show(event, this.preview.svg.getBoundingClientRect());
  }
  private transferSelection(event: PointerEvent) {
    if (
      !this.fields.pending ||
      !this.variant ||
      this.selected.kind === 'artwork-catalog' ||
      this.form.root.contains(event.target as Node)
    )
      return;
    if (event.button !== 0 && event.button !== 2) return;
    const selection = selectionAt(this.variant, event.target as Element);
    if (!selection) return;
    event.preventDefault();
    event.stopImmediatePropagation();
    if (this.completion.isComposing) return;
    const request = ++this.selectionRequest;
    const epoch = this.model?.revision.epoch;
    void this.finishFields().then((ok) => {
      if (
        !ok ||
        request !== this.selectionRequest ||
        this.model?.revision.epoch !== epoch ||
        !this.variant
      )
        return;
      this.selected = reconcileSelection(this.variant, selection);
      this.interaction.update(this.variant, selectedTable(this.variant, this.selected));
      this.renderProperties();
      this.paintSelection();
      this.preview.svg.focus();
    });
  }
  /** Complete contextual input before leaving, preserving invalid or explicitly staged fields. */
  async prepareSwitch() {
    if (!this.active) return true;
    if (this.working || this.completion.isComposing) return false;
    if (this.fields.pending && this.selected.kind === 'artwork-catalog') return false;
    const ok = await this.finishFields();
    if (!ok) this.form.focus();
    return ok;
  }
  private async finishFields() {
    try {
      await this.commitProperties();
      return true;
    } catch (error) {
      this.note.textContent = errorText(error);
      this.status(errorText(error), true);
      return false;
    }
  }
  private renderProperties() {
    this.navigator.select(this.selected);
    if (this.variant)
      this.form.render(
        this.variant,
        this.selection,
        this.selected.kind === 'artwork' ? this.selected.id : undefined,
        this.selected.kind === 'artwork-catalog',
        this.selectedCells,
        this.selected.kind === 'cells' && !!this.selected.whole,
      );
  }
  private paintSelection() {
    this.refreshActions();
    this.publishStatus();
    this.artworkInteraction?.paintGrips();
    for (const node of this.preview.svg.querySelectorAll<SVGElement>('[data-template-graphic]')) {
      node.toggleAttribute(
        'data-artwork-selected',
        this.selected.kind === 'artwork' && node.dataset.templateGraphic === this.selected.id,
      );
    }
  }
  private publishStatus() {
    const count = this.selected.kind === 'cells' ? this.selected.cells.length : 0;
    const selection =
      this.selected.kind === 'artwork'
        ? '1 artwork selected'
        : count
          ? `${count} ${count === 1 ? 'cell' : 'cells'} selected`
          : 'No selection';
    this.shell.surfaces.status('template', { selection, zoom: editorZoom(this.preview.svg) });
  }
  private selectArtwork(id: string, focus = false) {
    if (this.fields.pending || !this.variant?.graphics.some((g) => g.id === id)) return;
    this.selected = { kind: 'artwork', id };
    this.interaction.update(this.variant, null);
    this.renderProperties();
    this.paintSelection();
    if (focus) this.focus();
  }
  private clearSelection() {
    if (this.fields.pending) {
      this.status('Apply or revert the edited fields before changing selection.', true);
      return false;
    }
    if (this.uiBusy || this.working || !this.variant) return false;
    this.selected = { kind: 'paper' };
    this.interaction.update(this.variant, null);
    this.renderProperties();
    this.paintSelection();
    this.note.textContent = '';
    return true;
  }
  private changed() {
    this.fields.mark();
  }
  private selectWholeTable(table: TemplateTable) {
    if (!this.selectGroup(table, table.cells)) return;
    this.selected = {
      kind: 'cells',
      table: table.id,
      cells: table.cells.map((cell) => cell.id),
      whole: true,
    };
    this.focus();
    this.interaction.selection(table, table.cells);
    this.paintSelection();
    this.renderProperties();
  }
  private selectGroup(table: TemplateTable, cells: TemplateCell[]) {
    if (this.uiBusy || this.operating || this.fields.pending || !cells.length) return false;
    this.selected = { kind: 'cells', table: table.id, cells: cells.map((c) => c.id) };
    this.renderProperties();
    this.paintSelection();
    if (cells.length > 1)
      this.note.textContent = `${cells.length} cells selected. Formatting applies to captions and contents in all selected cells.`;
    else this.note.textContent = '';
    return true;
  }
  private select(table: TemplateTable, cell: TemplateCell) {
    if (!this.selectGroup(table, [cell])) return;
    this.interaction.selection(table, [cell]);
    this.focusProperties();
  }
  update(view: TemplateView | null, retained = false) {
    const previous = this.model;
    this.visible = !!view;
    if (view || !retained) this.model = view;
    if (!view) {
      if (!retained) {
        this.fields.reset();
        this.selected = { kind: 'paper' };
      }
      this.shell.ribbon.setTemplateContext(false);
      return;
    }
    this.shell.ribbon.setTemplateContext(true);
    const changed =
      previous?.revision.epoch !== view.revision.epoch ||
      previous?.revision.sequence !== view.revision.sequence;
    const reset = previous?.revision.epoch !== view.revision.epoch;
    this.variant = view.variants.find((v) => v.id === view.selected) ?? view.variants[0];
    if (reset) {
      this.selected = { kind: 'paper' };
    }
    if (changed || !this.fields.pending) {
      this.fields.reset();
      this.selected = reconcileSelection(this.variant, this.selected);
      this.renderProperties();
    }
    this.navigator.update(view, this.variant);
    this.navigator.select(this.selected);
    this.note.textContent = view.catalog_error ?? '';
    this.interaction.update(
      this.variant,
      this.selection ? { table: this.selection.table, cells: this.selectedCells } : null,
    );
    this.artworkInteraction.update(this.variant);
    this.preview.render(this.variant, reset);
    this.refreshActions();
    document.title = `${view.dirty || view.pending || this.fields.pending ? '● ' : ''}${this.variant.name} — Template — ŒCAD`;
  }
  pictureTarget(): PictureTarget | null {
    if (!this.variant || this.fields.pending || this.working) return null;
    return templatePictureTarget({
      context: this.context(),
      proposal: this.form.proposal(),
      variant: this.variant,
      selected: this.selected,
      selectedCells: this.selectedCells,
      cell: this.selection?.cell ?? null,
      apply: this.apply,
      selectArtwork: (id) => this.selectArtwork(id, false),
    });
  }
  commitProperties(): Promise<void> {
    return this.fields.commit();
  }
  confirmLibraryDeletion() {
    this.navigator.confirmLibraryDeletion();
  }
  async focusLibrary() {
    if (native) await invoke('open_template_library', { client: await nativeClient() });
    else this.navigator.focusCatalog();
  }
  async operation(id: string, source?: string) {
    const reply = await send({
      type: 'template_operation',
      context: this.context(),
      action: id,
      source: source ?? null,
      values: null,
      input: inputId(),
    });
    if (id === 'template.properties.revert') {
      this.fields.reset();
    }
    await this.apply(reply);
  }
  setBusy(busy: boolean) {
    this.uiBusy = busy;
    const locked = busy || this.operating || this.fields.working || this.gestureActive;
    for (const geometry of this.inspectorContent.querySelectorAll<HTMLElement>(
      '[data-template-geometry]',
    ))
      geometry.inert = locked;
    for (const input of [this.navigator.root, this.inspectorContent, this.canvas].flatMap((root) =>
      Array.from(
        root.querySelectorAll<
          HTMLInputElement | HTMLTextAreaElement | HTMLSelectElement | HTMLButtonElement
        >('input,textarea,select,button'),
      ),
    ))
      if (
        !input.closest(
          '[data-template-text-editor],[data-template-geometry],.shape-parameter,.live-dimensions',
        )
      )
        input.disabled = locked;
    this.navigator.lockCatalog(locked, !!this.model?.dirty || this.fields.pending);
  }
  focus() {
    this.preview.svg.focus();
  }
  private focusProperties() {
    this.shell.panes.show('properties');
    this.form.focus();
  }
  properties() {
    setTimeout(() => {
      if (this.active) this.focusProperties();
    }, 0);
  }
  draw(
    kind: 'text' | 'line' | 'polyline' | 'rectangle' | 'ellipse' | 'circle' | 'polygon' | 'move',
  ) {
    this.artworkInteraction.start(kind);
  }
  artwork() {
    if (this.fields.pending || this.gestureActive) return;
    this.selected = { kind: 'artwork-catalog' };
    this.interaction.update(this.variant!, null);
    this.renderProperties();
    this.paintSelection();
    this.shell.panes.show('properties');
    this.form.focusArtwork();
  }
  tables(operation: string) {
    if (this.variant)
      this.tableTools.open(
        this.context(),
        this.variant,
        this.selection,
        operation,
        this.selectedCells.map((c) => c.id),
      );
  }
  camera() {
    return this.preview.cameraBox();
  }
  restoreCamera(box: number[]) {
    this.preview.restoreCamera(box);
    this.focus();
  }
  fit() {
    this.preview.fit();
    this.focus();
  }
  private async work(operation: () => Promise<void>) {
    if (this.operating) return;
    this.operating = true;
    this.controls();
    try {
      await operation();
    } catch (e) {
      this.note.textContent = errorText(e);
      this.status(errorText(e), true);
    } finally {
      this.operating = false;
      this.controls();
    }
  }
}
