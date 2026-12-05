import { showProjectBrowser } from './workspace/project-browser';
import { GlobalLabelSelection } from './global-label-selection';
import { ManufacturerLibrary } from './workspace/manufacturer-library';
import { lastShapeAction } from './shared/controls/shape-repeat';
import { CableLibrary } from './workspace/cable-library';
import { beginSheetDrag } from './editors/sheet/sheet-drag';
import { selectionActionIds } from './workspace/selection-action-ids';
import { SheetInspection } from './workspace/sheet-inspection';
import { makeActionContext } from './workspace/action-context';
import { WorkspaceNavigation } from './workspace/workspace-navigation';
import { EditorCameras } from './workspace/editor-cameras';
import { PlacementContinuation } from './shared/tools/placement-continuation';
import { ActionAvailability } from './workspace/action-availability';
import { WorkspaceReports } from './workspace/workspace-reports';
import { WorkspaceOperations } from './workspace/operations';
import { DesignSearchNavigation } from './workspace/design-search-navigation';
import { ObjectNavigation } from './workspace/object-navigation';
import { ObjectPicker } from './workspace/object-picker';
import { LinkedHighlight } from './workspace/linked-highlight';
import { ElectricalContextMenu } from './workspace/electrical-context-menu';
import { PreferencesDialog } from './workspace/preferences-dialog';
import { SymbolLibraryDialog } from './workspace/symbol-library-dialog';
import { SymbolEditor } from './editors/symbol/symbol-editor';
import { SymbolPlacement } from './editors/sheet/symbol-placement';
import { CapturedActionState } from './shared/tools/action-state';
/** Desktop composition root: concrete UI owners connect to one guarded Rust bridge. */
import { SheetSelection } from './editors/sheet/sheet-selection';
import { SheetTools } from './editors/sheet/sheet-tools';
import { SnapshotReconciler } from './workspace/snapshot-reconciler';
import { ReplyEffects } from './workspace/reply-effects';
import { DesktopInput } from './workspace/desktop-input';
import { NewProjectDialog } from './workspace/new-project-dialog';
import { CommandPalette } from './workspace/command-palette';
import { PictureDialog } from './shared/controls/picture-dialog';
import './style.css';
import { updateActionControls } from './workspace/action-controls';
import { createShell } from './workspace/shell';
import { DrawingCanvas } from './canvas';
import { DefaultsDialog } from './defaults';
import { MetadataDialog } from './metadata';
import { ProfilesDialog } from './profiles';
import { SheetsDialog } from './sheets';
import { TemplateRevisionDialog } from './workspace/template-revision-dialog';
import { SheetWorkspace } from './editors/sheet/sheet-workspace';
import { TemplateEditor } from './editors/template/template-editor';
import { EditorWorkspace } from './workspace/editor-workspace';
import { editInlineAnnotation } from './editors/sheet/inline-annotation';
import { SheetProperties } from './editors/sheet/sheet-properties';
import { SheetPropertyDraft } from './editors/sheet/sheet-property-draft';
import { ProjectMenu } from './project-menu';
import { ProjectExplorer } from './project-explorer';
import { errorText, inputId, native, send } from './bridge/transport';
import { artworkDrag } from './editors/sheet/rectangle-drag';
import { keyOf, type Context, type Reply, type Target } from './bridge/types';
const shell = createShell((id, captured) => void action(id, captured), context, buttons);
const preferencesDialog = new PreferencesDialog(shell.panes, buttons, status, async () => {
  const reply = await send({ type: 'load_user_defaults' });
  if (!reply.defaults) throw new Error('New-project defaults are unavailable');
  if (preferencesDialog.active) defaults.open(null, reply.defaults);
});
const propertyDraft: SheetPropertyDraft = new SheetPropertyDraft({
  apply,
  refresh: () => sheetSelection.inspect(),
  changed: buttons,
  status,
  blocked: () => input.composing || toolActive(),
});
const sheetProperties = new SheetProperties(shell, propertyDraft, (height) =>
  drawing.previewTextHeight(height),
);
let navigation: WorkspaceNavigation | undefined;
let reports: WorkspaceReports | undefined;
let inspection: SheetInspection | undefined;
let objectPicker: ObjectPicker | undefined;
let pendingPick: NonNullable<Reply['object_pick']> | null = null;
let highlights: LinkedHighlight | undefined;
let objectNavigation: ObjectNavigation | undefined;
let tools: SheetTools | undefined;
let templateEditor: TemplateEditor;
let symbolEditor: SymbolEditor;
let editors: EditorWorkspace;
const operations = new WorkspaceOperations({
  apply,
  changed: buttons,
  status,
  flush: async () => {
    await objectNavigation?.flush();
    const pick = pendingPick;
    pendingPick = null;
    if (pick) objectPicker?.open(pick);
  },
});
const drawingActions = new CapturedActionState(buttons, 'drawing_actions', selectionActionIds);
const availability = new ActionAvailability({
  snapshot: () => snapshots.current,
  composing: () => input.composing,
  view: () => paper.view,
  sheet: () => paper.id,
  gesture: () => drawing.gestureActive,
  symbolEnabled: (id, enabled) => symbolEditor.actionEnabled(id, enabled),
  templateEnabled: (id, enabled) => templateEditor.actionEnabled(id, enabled),
  drawingEnabled: (id, enabled) => drawingActions.enabled(id, enabled),
  targets: () => sheetSelection.targets,
  objectViews: () => sheetSelection.objectViews,
  native,
  navigation: (id) =>
    id === 'hierarchy.back' ? (navigation?.canBack() ?? false) : (navigation?.canOpen() ?? false),
});
const drawing = new DrawingCanvas(
  shell,
  choose,
  (targets, add) => sheetSelection.selectMany(targets, add),
  () => snapshots.current,
);
const sheetSelection: SheetSelection = new SheetSelection({
  snapshot: () => snapshots.current,
  context,
  view: () => paper.view,
  locked: () =>
    operations.busy ||
    !!objectPicker?.active ||
    !!objectNavigation?.active ||
    toolActive() ||
    drawing.gestureActive ||
    input.composing,
  pending: () => propertyDraft.pending,
  prepare: () => sheetProperties.prepareSwitch(),
  openSheet: (id, captured) =>
    editors.openSheet(
      id,
      captured ? { project: snapshots.current!.project_handle, context: captured } : undefined,
    ),
  focusCanvas: () => shell.canvas.focus(),
  located: (target, onSheet) => {
    shell.panes.show('properties');
    if (onSheet) drawing.reveal(target);
  },
  changed: selectionChanged,
  render: renderInspector,
  status,
});
const snapshots: SnapshotReconciler = new SnapshotReconciler({
  shell,
  selection: sheetSelection,
  controllers: () => ({
    shell,
    paper,
    drawing,
    explorer,
    templateEditor,
    symbolEditor,
    editors,
    propertyDraft,
  }),
  resetSequence: () => {
    input.pendingSequence = false;
  },
  clearTools,
  controls: buttons,
  action: (id) => void action(id),
});
const input: DesktopInput = new DesktopInput({
  controls: buttons,
  snapshot: () => snapshots.current,
  context,
  drawing,
  tools: () => tools!,
  template: () => templateEditor,
  blocked: () =>
    operations.busy ||
    propertyDraft.working ||
    propertyDraft.importing ||
    symbolEditor?.working ||
    shell.palette.open ||
    preferencesDialog.active ||
    manufacturerLibrary.active ||
    cableLibrary.active ||
    newProject.active ||
    pictures.active ||
    symbols.active ||
    defaults.active ||
    metadata.active ||
    profiles.active ||
    sheets.active ||
    templateRevision.active ||
    projectMenu.active ||
    electricalMenu.active ||
    !!objectPicker?.active ||
    !!objectNavigation?.active ||
    templateEditor.tableActive ||
    (templateEditor.working && !templateEditor.gestureActive),
  run,
  apply,
});
const continuation = new PlacementContinuation({
  snapshot: () => snapshots.current,
  context,
  blocked: () =>
    libraryBlocked() || drawing.gestureActive || templateEditor.active || symbolEditor.active,
  status,
});
tools = new SheetTools({
  continuation,
  shell,
  drawing,
  apply,
  controls: buttons,
  status,
  choose: (target) => choose(target, false),
  cancel: () => void action('placement.cancel'),
});
const manufacturerLibrary = new ManufacturerLibrary({
  app: shell.app,
  apply,
  context,
  changed: buttons,
});
const cableLibrary = new CableLibrary({
  app: shell.app,
  apply,
  context,
  changed: buttons,
  canUse: () => !symbolEditor.active && !templateEditor.active,
});
const symbolLibrary = new SymbolLibraryDialog({ apply, context });
const newProject = new NewProjectDialog(shell, apply);
const pictures = new PictureDialog(shell.app);
const symbols = new SymbolPlacement(
  shell.app,
  apply,
  (context, values) => tools!.symbol.begin(context, values),
  continuation,
);
const defaults = new DefaultsDialog(shell, apply, status);
const metadata = new MetadataDialog(shell, apply, status);
const profiles = new ProfilesDialog(shell, apply, status);
const sheets = new SheetsDialog(shell, apply, status);
const templateRevision = new TemplateRevisionDialog(shell, apply);
const paper = new SheetWorkspace(
  shell,
  drawing,
  (restored) => sheetSelection.restore(restored),
  () => sheetSelection.targets,
  () => void action('drawing.sheets.edit'),
);
drawing.netLabelEnabled = () => !libraryBlocked() && !drawing.gestureActive;
const globalLabelSelection = new GlobalLabelSelection(shell, drawing, {
  snapshot: () => snapshots.current,
  context,
  sheet: () => paper.id,
  view: () => paper.view,
  clearObjectSelection: () => {
    if (sheetSelection.targets.length) void choose(null, false);
  },
  apply,
});
drawing.inspectNetLabel = (label, drop, rename) => globalLabelSelection.select(label, drop, rename);
drawing.connectionLabelEdit = (id) => {
  if (!libraryBlocked() && !drawing.gestureActive && !tools?.active)
    void tools!.connectionLabels.edit(context(), id);
};
drawing.hierarchyFollow = (kind, id) => {
  if (!libraryBlocked() && !drawing.gestureActive && !tools?.active)
    void tools!.hierarchy.follow(context(), kind, id);
};
drawing.hierarchyInspect = (scene, cable) => {
  if (!libraryBlocked() && !drawing.gestureActive && !tools?.active)
    tools!.hierarchy.inspect(context(), scene, cable);
};
drawing.navigateSheet = (id) => {
  void editors.openSheet(id);
};
const projectMenu = new ProjectMenu(
  shell,
  () => !!snapshots.current?.actions.find((a) => a.id === 'drawing.sheet.paste')?.enabled,
  refreshActionControls,
  async (id, captured, sheetId) => {
    if (!sheetId) return action(id, captured);
    const snapshot = snapshots.current;
    if (!snapshot || JSON.stringify(captured.revision) !== JSON.stringify(snapshot.revision))
      return;
    if (
      [
        'drawing.sheet.folder',
        'drawing.sheet.delete',
        'drawing.sheet.rename',
        'drawing.sheet.copy',
        'drawing.sheet.paste',
      ].includes(id) &&
      !symbolEditor.active &&
      !templateEditor.active
    ) {
      const sheet = snapshot.sheets.find((row) => row.id === sheetId);
      if (sheet)
        await action(id, {
          ...captured,
          sheet: sheet.id,
          view: sheet.view,
          selection: [],
          route_segment: null,
          route_segments: {},
          cable_segments: {},
          focus: 'tree',
        });
      return;
    }
    if (paper.id !== sheetId || symbolEditor.active || templateEditor.active) {
      if (
        !(await editors.openSheet(sheetId, { project: snapshot.project_handle, context: captured }))
      )
        return;
    }
    if (paper.id !== sheetId) return;
    await action(id, {
      ...context(),
      revision: captured.revision,
      selection: [],
      route_segment: null,
      route_segments: {},
      cable_segments: {},
    });
  },
);
function openSheetMenu(event: MouseEvent, id: string) {
  if (!id || libraryBlocked() || drawing.gestureActive) return;
  projectMenu.openSheet(event, context(), id);
}
const electricalMenu: ElectricalContextMenu = new ElectricalContextMenu({
  shell,
  context,
  choose: (target, origin) => choose(target, false, origin === 'canvas'),
  blocked: () =>
    libraryBlocked() || drawing.gestureActive || templateEditor.active || symbolEditor.active,
  label: (target) =>
    snapshots.current?.objects.find((row) => keyOf(row.target) === keyOf(target))?.label ??
    target.kind,
  dispatch: (id, captured) => {
    if (id === 'drawing.selection.other') objectPicker?.fromMenu();
    void action(id, captured);
  },
  changed: buttons,
  status,
});
drawing.objectContextMenu = (event, target) => {
  objectPicker?.contextAt(event);
  void electricalMenu.open(event, target, 'canvas');
};
const explorer = new ProjectExplorer(
  shell,
  choose,
  (id) => {
    void editors.openSheet(id);
  },
  openSheetMenu,
  (id) => void action(id),
  (event, document, folder) => projectMenu.open(event, context(), document, folder),
  (event, target) => void electricalMenu.open(event, target),
  {
    enabled: () =>
      !propertyDraft.pending && !input.composing && availableAction('drawing.sheets.edit', true),
    context,
    file: (id, folder, captured) =>
      run(async () => {
        if (propertyDraft.pending || input.composing) return;
        await apply(
          await send({
            type: 'change_sheet',
            operation: 'folder',
            id,
            folder,
            index: 0,
            context: captured,
            input: inputId(),
          }),
        );
        status('Sheet folder updated');
      }),
    move: (id, index, captured) =>
      run(async () => {
        if (propertyDraft.pending || input.composing) return;
        await apply(
          await send({
            type: 'change_sheet',
            context: captured,
            id,
            operation: 'move',
            index,
            input: inputId(),
          }),
        );
        status('Sheet order updated · one undo operation');
      }),
  },
);
templateEditor = new TemplateEditor(
  shell,
  context,
  apply,
  status,
  (id, captured) => void action(id, captured),
  buttons,
);
symbolEditor = new SymbolEditor(shell, context, apply, (id) => void action(id), buttons, status);
editors = new EditorWorkspace(
  shell,
  paper,
  templateEditor,
  symbolEditor,
  context,
  apply,
  run,
  () =>
    !operations.busy &&
    !toolActive() &&
    !drawing.gestureActive &&
    !templateEditor.working &&
    !input.composing &&
    !manufacturerLibrary.active &&
    !cableLibrary.active &&
    !document.querySelector('dialog[open]'),
  () => sheetProperties.prepareSwitch(),
);
const designSearch = new DesignSearchNavigation({
  snapshot: () => snapshots.current,
  context,
  pending: () => propertyDraft.pending || propertyDraft.working || input.composing,
  blocked: () => libraryBlocked() || drawing.gestureActive,
  run,
  dispatch: dispatchAction,
  openSheet: (id, captured) => editors.openSheet(id, captured),
  status,
});
const palette = new CommandPalette(shell, {
  snapshot: () => snapshots.current,
  context,
  available: availableAction,
  navigationReason: () => designSearch.reason(),
  navigate: (row, captured) => designSearch.open(row, captured),
  action: (id, captured) => void action(id, captured),
});
reports = new WorkspaceReports({
  shell,
  snapshot: () => snapshots.current,
  context,
  blocked: () => libraryBlocked() || drawing.gestureActive,
  run,
  dispatch: dispatchAction,
  locate: (target, sheet, revision) => sheetSelection.locate(target, sheet, revision, true),
  status,
});
inspection = new SheetInspection(sheetProperties, {
  context,
  snapshot: () => snapshots.current,
  targets: () => sheetSelection.targets,
  blocked: () =>
    operations.busy ||
    propertyDraft.pending ||
    input.composing ||
    toolActive() ||
    drawing.gestureActive ||
    templateEditor.active ||
    symbolEditor.active,
  run,
  apply,
  changed: buttons,
  focus: () => shell.canvas.focus(),
  action: (id, captured) => void action(id, captured),
});
navigation = new WorkspaceNavigation({
  shell,
  snapshot: () => snapshots.current,
  context,
  run,
  apply,
  status,
  changed: buttons,
  blocked: () =>
    libraryBlocked() ||
    templateEditor.pending ||
    symbolEditor.pendingFields ||
    templateEditor.gestureActive,
  busy: () => operations.busy,
  protectedInput: () =>
    propertyDraft.pending ||
    input.composing ||
    toolActive() ||
    drawing.gestureActive ||
    templateEditor.pending ||
    symbolEditor.pendingFields ||
    templateEditor.gestureActive,
  action: (id, captured) => void action(id, captured),
  cameras: new EditorCameras({ drawing, paper, template: templateEditor, symbol: symbolEditor }),
});
function openProjectBrowser() {
  if (snapshots.current)
    showProjectBrowser(shell.app, snapshots.current, apply, () => void action('document.new'));
}
const effects = new ReplyEffects({
  openProjectBrowser,
  shell,
  selection: sheetSelection,
  snapshot: () => snapshots.current,
  context,
  apply,
  renderInspector,
  status,
  openAppearance: () => preferencesDialog.open(),
  openCameraViews: () => navigation?.openViews(),
  repeatShape: async () => {
    const target = repeatShapeAction();
    if (target && availableAction('drawing.shape.repeat', true))
      await dispatchAction(target, { ...context(), focus: 'canvas' });
    else status('Place a shape in this editor before repeating it.');
  },
  openPalette: () => palette.open(),
  queueObjectPick: (pick) => {
    if (operations.busy) pendingPick = structuredClone(pick);
    else objectPicker?.open(pick);
  },
  queueObjectNavigation: (row) => objectNavigation?.receive(row),
  queueObjectLocations: (row) => objectNavigation?.locations(row),
  refreshDiagnostics: () => void action('reports.diagnostics'),
  showTrace: (report) => reports?.trace.show(report),
  showBom: (report) => reports?.bom.show(report),
  reviewDiagnostic: (id, target, revision) => void reviewDiagnostic(id, target, revision),
  controllers: () => ({
    tools: tools!,
    drawing,
    paper,
    templateEditor,
    symbolEditor,
    editors,
    explorer,
    pictures,
    symbols,
    symbolLibrary,
    cableLibrary,
    manufacturerLibrary,
    sheets,
    templateRevision,
    profiles,
    metadata,
    defaults,
    newProject,
  }),
});
function toolActive() {
  return (tools?.active ?? false) || (symbolEditor?.gestureActive ?? false);
}
function clearTools() {
  drawing.clearRouteSection();
  tools?.clear();
}
drawing.sectionAllowed = () => !libraryBlocked();
drawing.sectionChanged = buttons;
drawing.startMove = async (target, point) => {
  const grip = point.rectangleGrip ?? point.artworkVertex;
  if (grip !== undefined) {
    const row = snapshots.current?.scene.find((r) => keyOf(r.target) === keyOf(target));
    if (
      !row ||
      row.target.kind !== 'polyline' ||
      operations.busy ||
      toolActive() ||
      propertyDraft.pending
    )
      return null;
    const captured = context();
    if (captured.selection.length !== 1 || keyOf(captured.selection[0]) !== keyOf(target))
      return null;
    let vertices = row.rectangle_vertices;
    if (typeof grip === 'number') {
      try {
        const reply = await send({ type: 'inspect', context: captured });
        vertices = reply.properties?.find(
          (property) => property.key === 'drawing_vertices',
        )?.artwork_vertices;
      } catch (error) {
        status(String(error), true);
        return null;
      }
      if (!vertices?.[grip]) return null;
    }
    if (!vertices) return null;
    return artworkDrag(
      row,
      point,
      vertices,
      grip,
      (r) => drawing.preview([r]),
      () => drawing.clearPreview(),
      async (points) => {
        if (
          propertyDraft.pending ||
          snapshots.current?.revision.epoch !== captured.revision.epoch ||
          snapshots.current.revision.sequence !== captured.revision.sequence ||
          sheetSelection.targets.length !== 1 ||
          !sheetSelection.targets.some((t) => keyOf(t) === keyOf(target))
        )
          return;
        propertyDraft.bind(captured);
        propertyDraft.stage({
          [typeof grip === 'number' || row.shape === 'ellipse'
            ? 'artwork_vertices'
            : 'rectangle_vertices']: JSON.stringify(points),
        });
        await propertyDraft.complete();
      },
    );
  }
  return beginSheetDrag(
    {
      blocked: () => !snapshots.current || operations.busy || toolActive() || propertyDraft.pending,
      targets: () => sheetSelection.targets,
      context,
      tools: () => tools,
    },
    target,
    point,
  );
};
shell.connection.textContent = native ? 'Desktop · Rust' : 'Browser harness · Rust';
function status(message: string, error = false) {
  shell.statusText.textContent = message;
  shell.statusText.title = message;
  shell.statusText.classList.toggle('error', error);
}
function context(): Context {
  if (!snapshots.current) throw new Error('The document is not ready');
  return makeActionContext({
    snapshot: snapshots.current,
    focus: input.focus,
    sheet: { id: paper.id, view: paper.view },
    selected: sheetSelection.targets,
    routeSegment: drawing.routeSegment,
    routeSegments: drawing.routeSegments,
    cableSegments: drawing.cableSegments,
    symbol: symbolEditor,
    template: templateEditor,
  });
}
function repeatShapeAction() {
  return lastShapeAction(
    snapshots.current?.symbol_editor
      ? 'symbol'
      : snapshots.current?.template_editor
        ? 'template'
        : 'sheet',
  );
}
function availableAction(id: string, enabled: boolean, focus?: string, sheet?: string) {
  if (
    (id === 'drawing.sheet.copy' || id === 'drawing.sheet.paste') &&
    (focus ?? input.focus) !== 'tree' &&
    !projectMenu.active
  )
    return false;
  if (id === 'drawing.sheet.copy')
    return enabled && !!(projectMenu.targetSheet || (sheet ?? paper.id)) && !drawing.gestureActive;
  if (id === 'drawing.rectangle.fillet' || id === 'drawing.rectangle.chamfer') {
    const control = shell.surfaces.rectangleControl(
      id === 'drawing.rectangle.fillet' ? 'fillet' : 'chamfer',
    );
    const selected = templateEditor?.active
      ? templateEditor.selectionContext?.kind === 'artwork'
      : symbolEditor?.active
        ? symbolEditor.selectionsContext.length === 1
        : sheetSelection.targets.length === 1;
    return (
      enabled &&
      selected &&
      !!control &&
      !toolActive() &&
      !drawing.gestureActive &&
      !templateEditor?.working &&
      !templateEditor?.pending &&
      !symbolEditor?.pendingFields &&
      !propertyDraft.pending
    );
  }
  if (id === 'drawing.shape.repeat') {
    const target = repeatShapeAction();
    return (
      enabled &&
      !!target &&
      !toolActive() &&
      !templateEditor.gestureActive &&
      !input.composing &&
      !propertyDraft.pending &&
      !templateEditor.pending &&
      !symbolEditor.pendingFields &&
      !drawing.gestureActive &&
      availability.enabled(target, true)
    );
  }
  return availability.enabled(id, enabled);
}
highlights = new LinkedHighlight({
  shell,
  state: () =>
    snapshots.current ? { ...context(), object_links: snapshots.current.object_links } : null,
  blocked: () =>
    libraryBlocked() || drawing.gestureActive || templateEditor.active || symbolEditor.active,
});
drawing.rendered = () => highlights?.refresh();
drawing.cameraChanged = () => {
  highlights?.clear();
  objectPicker?.sync();
};
explorer.rendered = () => highlights?.refresh();
objectPicker = new ObjectPicker({
  shell,
  context,
  rows: () => snapshots.current?.scene ?? [],
  blocked: () =>
    !snapshots.current ||
    libraryBlocked() ||
    drawing.gestureActive ||
    templateEditor.active ||
    symbolEditor.active,
  preview: (target) => highlights?.preview(target),
  choose: (target, add, expected, baseline) => sheetSelection.pick(target, add, expected, baseline),
  changed: buttons,
  status,
});
objectNavigation = new ObjectNavigation({
  shell,
  context,
  busy: () => operations.busy,
  blocked: () =>
    libraryBlocked() || drawing.gestureActive || templateEditor.active || symbolEditor.active,
  run,
  apply,
  reveal: async (row) => {
    if (row.explorer) explorer.reveal(row.target, row.revision);
    else if (row.sheet) await sheetSelection.locate(row.target, row.sheet, row.revision);
  },
  preview: (target) => highlights?.preview(target),
  changed: buttons,
  status,
});
function libraryBlocked(): boolean {
  return (
    operations.busy ||
    toolActive() ||
    propertyDraft.pending ||
    symbolEditor.working ||
    templateEditor.working ||
    input.composing ||
    shell.palette.open ||
    preferencesDialog.active ||
    manufacturerLibrary.active ||
    cableLibrary.active ||
    newProject.active ||
    pictures.active ||
    symbols.active ||
    defaults.active ||
    metadata.active ||
    profiles.active ||
    sheets.active ||
    templateRevision.active ||
    projectMenu.active ||
    electricalMenu.active ||
    !!objectPicker?.active ||
    !!objectNavigation?.active ||
    templateEditor.tableActive
  );
}
function buttons() {
  const snapshot = snapshots.current;
  shell.undoSheetDeletion.hidden =
    !snapshot?.can_undo_sheet_deletion ||
    !!snapshot.template_editor ||
    !!snapshot.symbol_editor ||
    propertyDraft.pending;
  navigation?.sync();
  reports?.sync();
  if (shell.palette.open) palette.sync();
  objectNavigation?.sync();
  objectPicker?.sync();
  highlights?.refresh();
  if (snapshots.current) symbolLibrary.sync(context(), libraryBlocked());
  if (snapshots.current)
    drawingActions.refresh(
      electricalMenu?.capturedContext ?? context(),
      propertyDraft.pending ||
        toolActive() ||
        !!snapshots.current.template_editor ||
        !!snapshots.current.symbol_editor,
      snapshots.current.actions.some((a) => a.id === 'drawing.selection.paste' && a.enabled),
    );
  if (snapshots.current && propertyDraft.pending)
    document.title = `● ${snapshots.current.name} — ŒCAD`;
  for (const control of shell.inspector.querySelectorAll<
    HTMLInputElement | HTMLTextAreaElement | HTMLSelectElement | HTMLButtonElement
  >('input,textarea,select,button'))
    control.disabled =
      operations.busy ||
      propertyDraft.working ||
      propertyDraft.importing ||
      toolActive() ||
      drawing.gestureActive;
  templateEditor?.setBusy(operations.busy);
  symbolEditor?.setBusy(operations.busy);
  if (snapshots.current)
    explorer.setLocked(
      operations.busy ||
        propertyDraft.working ||
        propertyDraft.importing ||
        toolActive() ||
        drawing.gestureActive ||
        templateEditor.active ||
        symbolEditor?.active,
    );
  editors?.setLocked(
    operations.busy ||
      propertyDraft.working ||
      propertyDraft.importing ||
      toolActive() ||
      drawing.gestureActive ||
      templateEditor.working ||
      symbolEditor?.working ||
      input.composing,
  );
  refreshActionControls();
}
function refreshActionControls() {
  updateActionControls(
    document,
    snapshots.current?.actions ?? [],
    availableAction,
    operations.busy ||
      propertyDraft.working ||
      propertyDraft.importing ||
      templateEditor?.working ||
      symbolEditor?.working ||
      toolActive(),
    !!snapshots.current?.template_editor,
    !!snapshots.current?.symbol_editor,
    input.composing,
    (id, fallback) => drawingActions.reason(id, fallback),
    templateEditor?.active
      ? templateEditor.activeRibbonTool
      : symbolEditor?.active
        ? symbolEditor.activeRibbonTool
        : tools
          ? tools.activeRibbonTool
          : 'select',
  );
}
let appliedHostSequence = 0n;
async function apply(reply: Reply) {
  if (reply.host_sequence) {
    const sequence = BigInt(reply.host_sequence);
    if (sequence < appliedHostSequence) return;
    appliedHostSequence = sequence;
  }
  if (reply.host_destination && snapshots.current) {
    const destination = reply.host_destination,
      current = context();
    if (
      destination.view !== current.view ||
      destination.sheet !== current.sheet ||
      JSON.stringify(destination.revision) !== JSON.stringify(current.revision) ||
      current.editor
    ) {
      reply = { ...reply, request: null };
      status('The placement destination changed. Select the intended sheet and try again.', true);
    }
  }
  const browser = shell.app.querySelector<HTMLDialogElement>('.project-browser[open]');
  if (browser && reply.snapshot && browser.dataset.project !== reply.snapshot.project_handle)
    browser.close();
  if (await snapshots.apply(reply)) return;
  if (reply.host_sequence && BigInt(reply.host_sequence) < appliedHostSequence) return;
  await effects.apply(reply);
  if (snapshots.current) symbolLibrary.sync(context(), libraryBlocked());
}
function choose(target: Target | null, add: boolean, canvas = false) {
  return sheetSelection.choose(target, add, canvas);
}
function selectionChanged() {
  globalLabelSelection.clear();
  if (!snapshots.current) return;
  drawing.setSelection(sheetSelection.targets);
  editors?.update(snapshots.current!);
  explorer.update(snapshots.current!, sheetSelection.targets, paper.id);
  buttons();
  void sheetSelection.inspect().catch((error) => status(errorText(error), true));
}
async function run(operation: () => Promise<void>) {
  await operations.run(operation);
}
async function action(id: string, captured?: Context) {
  if ((id === 'workspace.ribbon.customize' || id === 'workspace.appearance') && input.composing)
    return;
  if (
    preferencesDialog.active ||
    manufacturerLibrary.active ||
    cableLibrary.active ||
    navigation?.active ||
    objectPicker?.active ||
    objectNavigation?.active
  )
    return;
  if (
    id.startsWith('project.subsystems.') &&
    id !== 'project.subsystems.update' &&
    (propertyDraft.pending || input.composing)
  )
    return;
  if (id === 'workspace.camera_views' && !navigation?.canOpen()) return;
  if (id === 'hierarchy.back' && !navigation?.canBack()) return;
  if (!snapshots.current || (toolActive() && id !== 'placement.cancel')) return;
  if (id === 'drawing.selection.other' && !objectPicker?.prepare(captured ?? context())) return;
  if (
    (id.startsWith('reports.bom.') ||
      ['reports.trace', 'reports.continuity'].includes(id) ||
      (id === 'drawing.selection.delete' && (captured ?? context()).route_segment != null)) &&
    (propertyDraft.pending || input.composing)
  ) {
    status('Finish or revert the pending field before this operation.', true);
    return;
  }
  const hadPending = propertyDraft.pending;
  const original = context();
  if (
    !id.startsWith('reports.bom.') &&
    !id.startsWith('drawing.grid.') &&
    !id.startsWith('workspace.panes.') &&
    !id.startsWith('workspace.layout.') &&
    ![
      'workspace.palette',
      'workspace.camera_views',
      'hierarchy.back',
      'reports.trace',
      'reports.continuity',
      'selection.properties',
      'workspace.ribbon.customize',
      'workspace.appearance',
    ].includes(id) &&
    !(await sheetProperties.prepareSwitch())
  )
    return;
  const intended = captured ?? original;
  const target =
    propertyDraft.committedRevision &&
    hadPending &&
    JSON.stringify(intended.revision) === JSON.stringify(original.revision)
      ? { ...intended, revision: propertyDraft.committedRevision }
      : intended;
  // Explicit menus/ribbons/palette actions target the drawing while retaining
  // the captured revision, view and selection. Keyboard routing keeps its focus rules.
  const sheetClipboard = id === 'drawing.sheet.copy' || id === 'drawing.sheet.paste';
  if (sheetClipboard && target.focus !== 'tree') return;
  if (!availableAction(id, true, target.focus, target.sheet ?? '')) return;
  if (
    symbolEditor.active &&
    !id.startsWith('drawing.grid.') &&
    !['placement.cancel', 'symbol.discard', 'workspace.camera_views'].includes(id) &&
    !(await symbolEditor.prepareSwitch())
  )
    return;
  const drawingAction =
    (id.startsWith('drawing.') && !id.startsWith('drawing.grid.') && !sheetClipboard) ||
    id.startsWith('symbol.draw.') ||
    id.startsWith('symbol.selection.') ||
    id.startsWith('symbol.pin.');
  if (drawingAction) {
    if (symbolEditor.active) symbolEditor.focus();
    else if (templateEditor.active) templateEditor.focus();
    else shell.canvas.focus();
  }
  let invocationContext = {
    ...(symbolEditor.active ? context() : target),
    focus: drawingAction ? 'canvas' : target.focus === 'text' ? 'workspace' : target.focus,
  };
  await run(async () => {
    if (id.startsWith('workspace.editor.')) {
      if (drawing.gestureActive || input.composing || !(await templateEditor.prepareSwitch()))
        return;
      invocationContext = { ...context(), focus: 'workspace' };
    }
    if (id === 'document.save' && templateEditor.pending) {
      await templateEditor.commitProperties();
      invocationContext = { ...context(), focus: 'workspace' };
    }
    await dispatchAction(id, invocationContext);
  });
  if (id === 'drawing.selection.other') objectPicker?.finishRequest();
}
/** Shared action delivery for normal surfaces and revision-captured diagnostic reviews. */
async function dispatchAction(id: string, invocationContext: Context) {
  await operations.dispatch(id, invocationContext);
}
async function reviewDiagnostic(
  id: 'drawing.conductor.termination' | 'project.cables.edit',
  target: Target,
  revision: Context['revision'],
) {
  const captured = await sheetSelection.diagnosticContext(target, revision);
  if (!captured) return;
  await run(async () => {
    if (
      symbolEditor.active ||
      templateEditor.active ||
      toolActive() ||
      input.composing ||
      JSON.stringify(snapshots.current?.revision) !== JSON.stringify(revision)
    )
      throw new Error('Refresh diagnostics before opening a review.');
    if (id === 'drawing.conductor.termination') {
      const eligibility = await send({ type: 'drawing_actions', context: captured });
      if (!eligibility.drawing_actions?.[id])
        throw new Error('The captured diagnostic target is unavailable. Refresh diagnostics.');
    }
    await dispatchAction(id, captured);
  });
}
function renderInspector(rows: import('./bridge/types').PropertyRow[]) {
  if (globalLabelSelection.render()) return;
  inspection?.render(rows);
  if (inspection) refreshActionControls();
}
inspection.bindCanvas(shell.canvas, () => propertyDraft.pending, choose);
shell.svg.addEventListener('dblclick', (event) => {
  if (
    event.button ||
    event.shiftKey ||
    event.metaKey ||
    event.ctrlKey ||
    event.altKey ||
    toolActive() ||
    operations.busy ||
    input.composing ||
    propertyDraft.pending ||
    propertyDraft.working ||
    drawing.gestureActive
  )
    return;
  // The SVG owns pointer capture, so the click target can be the root after selection.
  const hit = document
    .elementFromPoint(event.clientX, event.clientY)
    ?.closest<SVGGElement>('[data-object]');
  if (!hit || !shell.svg.contains(hit)) return;
  const row = snapshots.current?.scene.find(
    (r) =>
      r.target.kind === 'label' && r.view === paper.view && keyOf(r.target) === hit.dataset.object,
  );
  if (!row) return;
  if (sheetSelection.targets.length !== 1 || keyOf(sheetSelection.targets[0]) !== keyOf(row.target))
    void choose(row.target, false);
  const captured = context();
  if (captured.selection.length !== 1 || keyOf(captured.selection[0]) !== keyOf(row.target)) return;
  event.preventDefault();
  editInlineAnnotation(
    shell.canvas,
    hit.getBoundingClientRect(),
    row.label,
    captured,
    propertyDraft,
  );
});
shell.canvas.addEventListener('contextmenu', (event) => {
  if (event.defaultPrevented) return;
  event.preventDefault();
  const target = event.target as Element;
  if (target.closest('[data-object]')) void action('selection.properties');
  else if (!symbolEditor.active && !templateEditor.active) {
    objectPicker?.contextAt(event);
    electricalMenu.openCanvas(event);
  }
});
shell.canvas.addEventListener('keydown', (event) => {
  if (
    event.defaultPrevented ||
    event.target !== shell.canvas ||
    event.isComposing ||
    event.repeat ||
    symbolEditor.active ||
    templateEditor.active ||
    !(event.key === 'ContextMenu' || (event.shiftKey && event.key === 'F10'))
  )
    return;
  event.preventDefault();
  const box = shell.canvas.getBoundingClientRect();
  const at = new MouseEvent('contextmenu', { clientX: box.left + 16, clientY: box.top + 16 });
  objectPicker?.contextAt(at);
  electricalMenu.openCanvas(at);
});
if (native) {
  const captureLibraryContext = () => {
    if (snapshots.current) symbolLibrary.sync(context(), libraryBlocked());
  };
  document.addEventListener('focusin', captureLibraryContext);
  document.addEventListener('close', captureLibraryContext, true);
}
if (native) {
  void import('./workspace/project-close-dialog').then(({ listenForProjectClose }) =>
    listenForProjectClose(shell.app),
  );
  void import('@tauri-apps/api/event').then(({ listen }) =>
    listen<string>('ecad:close-blocked', (event) => status(event.payload, true)),
  );
}
void run(async () => {
  await apply(await send({ type: 'snapshot' }));
  status('Ready · electrical identities are shared across drawing views');
  if (native && snapshots.current && !snapshots.current.path) openProjectBrowser();
  else shell.canvas.focus();
});
