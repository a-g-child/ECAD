import { placeNetLabel } from '../net-label-placement';
import { openNamedNets } from '../named-nets';
import { openSheetFolder } from '../sheet-folder';
import { openConnectorDialog } from '../editors/sheet/connector-dialog';
import { openSymbolPartMapping } from './symbol-part-mapping';
import type { ManufacturerLibrary } from './manufacturer-library';
import { invoke } from '@tauri-apps/api/core';
import { native, nativeClient } from '../bridge/transport';
import type { CableLibrary } from './cable-library';
import { commitOwnership } from './ownership-edit';
import type { SymbolLibraryDialog } from './symbol-library-dialog';
import type { SymbolEditor } from '../editors/symbol/symbol-editor';
import type { SymbolPlacement } from '../editors/sheet/symbol-placement';
/** Route UI reply effects after snapshot reconciliation; authoritative edits stay behind the bridge. */
import type { Context, Reply, Snapshot, PropertyRow } from '../bridge/types';
import type { NewProjectDialog } from './new-project-dialog';
import type { Shell } from './shell';
import type { SheetSelection } from '../editors/sheet/sheet-selection';
import type { SheetWorkspace } from '../editors/sheet/sheet-workspace';
import type { SheetTools } from '../editors/sheet/sheet-tools';
import type { DrawingCanvas } from '../canvas';
import type { TemplateEditor } from '../editors/template/template-editor';
import type { EditorWorkspace } from './editor-workspace';
import type { ProjectExplorer } from '../project-explorer';
import type { PictureDialog } from '../shared/controls/picture-dialog';
import type { ProfilesDialog } from '../profiles';
import type { MetadataDialog } from '../metadata';
import type { DefaultsDialog } from '../defaults';
import type { TemplateRevisionDialog } from './template-revision-dialog';
import { SheetsDialog, sheetKindForRequest } from '../sheets';
import { renderReport, renderDiagnostics } from '../panels';
import { chooseFile, exportWireList, inputId, send } from '../bridge/transport';
export class ReplyEffects {
  constructor(
    private owner: {
      shell: Shell;
      selection: SheetSelection;
      controllers: () => {
        tools: SheetTools;
        drawing: DrawingCanvas;
        paper: SheetWorkspace;
        templateEditor: TemplateEditor;
        symbolEditor: SymbolEditor;
        editors: EditorWorkspace;
        explorer: ProjectExplorer;
        pictures: PictureDialog;
        symbols: SymbolPlacement;
        symbolLibrary: SymbolLibraryDialog;
        cableLibrary: CableLibrary;
        manufacturerLibrary: ManufacturerLibrary;
        sheets: SheetsDialog;
        templateRevision: TemplateRevisionDialog;
        profiles: ProfilesDialog;
        metadata: MetadataDialog;
        defaults: DefaultsDialog;
        newProject: NewProjectDialog;
      };
      snapshot: () => Snapshot | null;
      context: () => Context;
      apply: (reply: Reply) => Promise<void>;
      renderInspector: (rows: PropertyRow[]) => void;
      status: (message: string) => void;
      openAppearance: () => void;
      openProjectBrowser: () => void;
      openCameraViews: () => void;
      repeatShape: () => Promise<void>;
      openPalette: () => void;
      refreshDiagnostics: () => void;
      showBom: (report: NonNullable<Reply['bom']>) => void;
      showTrace: (report: NonNullable<Reply['physical_trace']>) => void;
      queueObjectLocations: (row: NonNullable<Reply['object_locations']>) => void;
      queueObjectPick: (pick: NonNullable<Reply['object_pick']>) => void;
      queueObjectNavigation: (navigation: NonNullable<Reply['object_navigation']>) => void;
      reviewDiagnostic: (
        action: 'drawing.conductor.termination' | 'project.cables.edit',
        target: import('../bridge/types').Target,
        revision: Snapshot['revision'],
      ) => void;
    },
  ) {}
  async apply(reply: Reply) {
    const shell = this.owner.shell;
    if (reply.bom) this.owner.showBom(reply.bom);
    if (reply.ownership) {
      await this.owner.apply(await commitOwnership(reply.ownership));
      this.owner.status(
        `${reply.ownership.action.endsWith('make_local') ? 'Occurrence made local' : 'Ancestry forgotten'} · one undo operation`,
      );
    }
    if (reply.request === 'rectangle_fillet' || reply.request === 'rectangle_chamfer') {
      const tool = reply.request === 'rectangle_fillet' ? 'fillet' : 'chamfer';
      const field = shell.surfaces.rectangleControl(tool);
      if (field) {
        shell.panes.show('properties');
        for (let node = field.parentElement; node; node = node.parentElement)
          if (node instanceof HTMLDetailsElement) node.open = true;
        requestAnimationFrame(() => field.focus());
      } else this.owner.status('Select a rectangle to edit its corners.');
    }
    if (reply.request === 'repeat_shape') await this.owner.repeatShape();
    if (reply.request === 'camera_views') this.owner.openCameraViews();
    if (reply.request === 'appearance_settings') this.owner.openAppearance();
    if (reply.request === 'ribbon_settings') {
      if (shell.panes.preferenceValue.ribbon) shell.panes.toggleRibbon();
      shell.ribbon.customize();
    }
    if (reply.request === 'grid_toggle') shell.grid.toggle();
    if (reply.request === 'grid_settings') shell.grid.open();
    const context = this.owner.context;
    if (reply.select && !reply.activate_sheet) this.owner.selection.restore(reply.select);
    const {
      tools,
      drawing,
      paper,
      templateEditor,
      editors,
      explorer,
      sheets,
      templateRevision,
      profiles,
      metadata,
      defaults,
      newProject,
    } = this.owner.controllers();
    if (reply.object_locations) this.owner.queueObjectLocations(reply.object_locations);
    if (reply.object_pick) this.owner.queueObjectPick(reply.object_pick);
    if (reply.object_navigation) {
      const navigation = reply.object_navigation;
      if (JSON.stringify(this.owner.snapshot()?.revision) !== JSON.stringify(navigation.revision)) {
        this.owner.status('The document changed. Select the object and try navigation again.');
      } else {
        this.owner.queueObjectNavigation(navigation);
      }
    }
    if (
      ['symbol_library', 'symbol_library_publish', 'symbol_library_place'].includes(
        reply.request ?? '',
      ) &&
      this.owner.snapshot()
    )
      await this.owner
        .controllers()
        .symbolLibrary.open(
          context(),
          this.owner.snapshot()!,
          reply.request === 'symbol_library_publish',
          reply.request === 'symbol_library_place',
        );
    if (reply.request === 'symbol_part_mapping') await openSymbolPartMapping(context);
    if (
      reply.manufacturer_library &&
      (reply.request === 'manufacturer_library' ||
        (!native &&
          reply.manufacturer_library.pending &&
          !this.owner.controllers().manufacturerLibrary.active))
    ) {
      if (native)
        await invoke('open_manufacturer_library', {
          context: { ...context(), focus: 'workspace' },
          client: await nativeClient(),
        });
      else this.owner.controllers().manufacturerLibrary.open(reply.manufacturer_library);
    }
    if (
      reply.cable_library &&
      ['cable_library', 'cable_library_new'].includes(reply.request ?? '')
    ) {
      const create = reply.request === 'cable_library_new';
      if (native)
        await invoke('open_cable_library', {
          context: { ...context(), focus: 'workspace' },
          client: await nativeClient(),
          create,
        });
      else this.owner.controllers().cableLibrary.open(reply.cable_library, create);
    }
    if (reply.request === 'new_project' && this.owner.snapshot())
      newProject.open(context(), this.owner.snapshot()!);
    if (reply.request === 'project_created') {
      shell.reportPane.hidden = true;
      explorer.show('pages');
      shell.canvas.focus();
    }
    if (reply.properties) {
      shell.panes.show('properties');
      this.owner.renderInspector(reply.properties);
    }
    if (reply.report) renderReport(shell, reply.report);
    if (reply.physical_trace) this.owner.showTrace(reply.physical_trace);
    if (reply.diagnostics)
      renderDiagnostics(
        shell,
        reply.diagnostics,
        (target, sheet, revision) => void this.owner.selection.locate(target, sheet, revision),
        () => void this.owner.refreshDiagnostics(),
        this.owner.reviewDiagnostic,
      );
    if (reply.request === 'export_wire_list' && reply.wire_export)
      await this.owner.apply(await exportWireList(reply.wire_export.token));
    if (reply.message) this.owner.status(reply.message);
    for (const kind of ['line', 'rectangle', 'circle', 'ellipse', 'polygon'] as const)
      if (reply.request === 'shape_' + kind) await tools.primitive.begin(context(), kind);
    if (reply.request === 'path') await tools.path.begin(context());
    if (reply.request === 'picture') this.openPicture();
    if (
      (reply.request === 'place_device' ||
        reply.request === 'review_device_placement' ||
        reply.request === 'place_symbol') &&
      this.owner.snapshot()
    )
      await this.owner
        .controllers()
        .symbols.open(
          context(),
          this.owner.snapshot()!,
          reply.request === 'place_symbol',
          reply.library_selection,
          reply.library_revision_number,
          reply.request === 'place_device' && !!reply.library_selection,
        );
    if (reply.request === 'connectors' && reply.drawing_context && this.owner.snapshot())
      openConnectorDialog(this.owner.snapshot()!, reply.drawing_context, this.owner.apply);
    if (reply.request === 'annotation') await tools.annotation.begin(context());
    if (reply.request === 'symbol_revision_review' && reply.symbol_adoption)
      tools.revision.begin(reply.symbol_adoption);
    if (reply.request === 'template_revision_review' && reply.template_adoption)
      templateRevision.open(reply.template_adoption);
    if (
      reply.subsystem_adoption &&
      (reply.request === 'subsystem_revision_review' ||
        (reply.snapshot && !tools.subsystemAdoption.active))
    )
      tools.subsystemAdoption.begin(reply.subsystem_adoption);
    if (
      reply.cable_parts &&
      (reply.request === 'cable_part_review' || (reply.snapshot && !tools.cableParts.active))
    )
      tools.cableParts.begin(reply.cable_parts);
    if (
      reply.manufacturer_parts &&
      (reply.request === 'manufacturer_part_review' ||
        (reply.snapshot && !tools.manufacturerParts.active))
    )
      tools.manufacturerParts.begin(reply.manufacturer_parts);
    if (
      reply.connection_labels &&
      (reply.request === 'connection_labels_review' ||
        (reply.snapshot && !tools.connectionLabels.active))
    )
      tools.connectionLabels.begin(reply.connection_labels);
    if (reply.request === 'hierarchy_review' && reply.hierarchy)
      tools.hierarchy.begin(reply.hierarchy);
    if (reply.request === 'terminal_bridge_review' && reply.terminal_bridges)
      tools.terminalBridges.begin(reply.terminal_bridges);
    if (reply.request === 'junction_review' && reply.junction) tools.junction.begin(reply.junction);
    if (reply.request === 'wire_numbering_review' && reply.wire_numbering)
      tools.numbering.begin(reply.wire_numbering);
    if (reply.request === 'cable_review' && reply.cables)
      tools.cables.begin(reply.cables, reply.cable_preset);
    if (reply.request === 'termination_review' && reply.termination)
      tools.termination.begin(reply.termination);
    if (reply.route_cut) await tools.routeCut.begin(reply.route_cut);
    if (reply.request === 'route_segment') await tools.routeSegment.begin(context());
    if (reply.request === 'move') await tools.movement.begin(context());
    if (reply.request && ['rotate', 'mirror', 'align', 'distribute'].includes(reply.request))
      await tools.layout.begin(context(), reply.request);
    if (reply.request === 'cancel_move') {
      drawing.clearRouteSection(true);
      templateRevision.clear();
      tools.clear();
      shell.canvas.focus();
    }
    if (reply.request === 'symbol_line' || reply.request === 'symbol_rectangle')
      await this.owner
        .controllers()
        .symbolEditor.draw(reply.request === 'symbol_line' ? 'line' : 'rectangle');
    if (reply.request === 'library_symbol_edit') {
      shell.ribbon.showSymbol();
      this.owner.controllers().symbolEditor.focus();
    }
    if (reply.request === 'symbol_save_as_new')
      await this.owner.controllers().symbolEditor.saveAsNew();
    if (reply.request === 'symbol_copy_saved') {
      shell.ribbon.showSymbol();
      this.owner.controllers().symbolEditor.fit();
      this.owner.controllers().symbolEditor.focus();
    }
    if (reply.request === 'symbol_validation')
      await this.owner.controllers().symbolEditor.validate();
    if (reply.request === 'symbol_arrange') await this.owner.controllers().symbolEditor.arrange();
    if (
      reply.request === 'symbol_circle' ||
      reply.request === 'symbol_polygon' ||
      reply.request === 'symbol_ellipse' ||
      reply.request === 'symbol_text' ||
      reply.request === 'symbol_path'
    )
      await this.owner
        .controllers()
        .symbolEditor.draw(
          reply.request.slice(7) as 'circle' | 'ellipse' | 'polygon' | 'text' | 'path',
        );
    if (reply.request === 'symbol_place_pin')
      await this.owner.controllers().symbolEditor.placePins();
    if (reply.request === 'symbol_selection_clear')
      await this.owner.controllers().symbolEditor.clearSelection();
    if (reply.request === 'symbol_select_copies')
      await this.owner.controllers().symbolEditor.selectCopies();
    if (reply.request === 'symbol_select_last_path')
      await this.owner.controllers().symbolEditor.selectLastPath();
    if (reply.request === 'symbol_fit') this.owner.controllers().symbolEditor.fit();
    if (reply.request === 'route_existing') await tools.wire.begin(context(), true);
    if (reply.line_session && reply.request) tools.modify.begin(reply.request, reply.line_session);
    if (reply.request === 'draw_cable' && reply.drawing_context)
      await tools.wire.begin(reply.drawing_context, false, true);
    if (reply.request === 'connect_terminals') await tools.wire.begin(context());
    if (reply.request === 'symbol_cancel') this.owner.controllers().symbolEditor.clearGesture();
    if (reply.request === 'fit') {
      drawing.fit();
    }
    if (reply.request === 'template_fit') templateEditor.fit();
    if (reply.request === 'template_properties') templateEditor.properties();
    const artworkTools = {
      template_draw_text: 'text',
      template_draw_line: 'line',
      template_draw_polyline: 'polyline',
      template_draw_rectangle: 'rectangle',
      template_draw_polygon: 'polygon',
      template_draw_circle: 'circle',
      template_draw_ellipse: 'ellipse',
      template_artwork_move: 'move',
    } as const;
    if (reply.request && reply.request in artworkTools)
      templateEditor.draw(artworkTools[reply.request as keyof typeof artworkTools]);
    if (reply.request === 'template_artwork') templateEditor.artwork();
    const tableOperations: Record<string, string> = {
      template_table_insert_row: 'insert_row',
      template_table_insert_column: 'insert_column',
      template_table_resize: 'resize',
      template_table_layout: 'layout',
      template_cell_split: 'split',
      template_cells_merge: 'merge',
      template_table_boundary: 'boundary',
    };
    if (reply.request && tableOperations[reply.request])
      templateEditor.tables(tableOperations[reply.request]);
    if (reply.request === 'template_apply_properties') await templateEditor.commitProperties();
    if (reply.request === 'template_library_delete') templateEditor.confirmLibraryDeletion();
    if (reply.request === 'template_library_focus' || reply.request === 'template_library')
      await templateEditor.focusLibrary();
    if (reply.activate_sheet) {
      editors.revealSheet(reply.activate_sheet);
      if (this.owner.snapshot()) editors.update(this.owner.snapshot()!);
      if (reply.select) {
        this.owner.selection.restore(reply.select);
        for (const target of reply.select) drawing.reveal(target);
      }
    }
    if (reply.request?.startsWith('editor_')) await editors.request(reply.request);
    if (reply.request === 'place_global_label' && reply.snapshot) {
      const start = (snapshot: Snapshot) => {
        const captured = {
          ...context(),
          revision: snapshot.revision,
          focus: 'canvas',
          selection: [],
        };
        if (!captured.view) return;
        placeNetLabel(
          shell.svg,
          snapshot,
          captured.view,
          null,
          async (attachment, name) => {
            await this.owner.apply(
              await send({
                type: 'place_named_label',
                context: captured,
                name,
                attachment,
                input: inputId(),
              }),
            );
          },
          undefined,
          () => {
            const current = this.owner.snapshot();
            if (
              current &&
              current.project_handle === snapshot.project_handle &&
              context().view === captured.view
            )
              start(current);
          },
        );
      };
      start(reply.snapshot);
    }
    if (reply.request === 'named_nets' && reply.snapshot) {
      const captured = {
        ...context(),
        revision: reply.snapshot.revision,
        selection: [],
        focus: 'workspace',
      };
      openNamedNets(
        shell.app,
        shell.svg,
        reply.snapshot,
        captured.view,
        async (id, net, attachment) => {
          await this.owner.apply(
            await send({
              type: 'edit_global_label',
              context: captured,
              id,
              net,
              attachment,
              input: inputId(),
            }),
          );
        },
        async (id, name) => {
          await this.owner.apply(
            await send({ type: 'edit_named_net', context: captured, id, name, input: inputId() }),
          );
        },
      );
    }
    if (reply.request === 'new_sheet_folder' && reply.folder_target && reply.snapshot) {
      const captured = {
        ...context(),
        revision: reply.snapshot.revision,
        sheet: null,
        view: null,
        selection: [],
        focus: 'tree',
        sheet_document: reply.folder_target.document,
        route_segment: null,
        route_segments: {},
        cable_segments: {},
      };
      openSheetFolder(shell.app, reply.folder_target, reply.snapshot, async (path) => {
        await this.owner.apply(
          await send({ type: 'create_page_folder', context: captured, path, input: inputId() }),
        );
      });
    }
    if (reply.request === 'sheet_folder' && reply.sheet_draft && reply.snapshot) {
      const sheet = reply.sheet_draft;
      const capturedFolderContext = {
        ...context(),
        revision: reply.snapshot.revision,
        sheet: sheet.id,
        view: sheet.view,
        selection: [],
        route_segment: null,
        route_segments: {},
        cable_segments: {},
      };
      openSheetFolder(shell.app, sheet, reply.snapshot, async (folder) => {
        await this.owner.apply(
          await send({
            type: 'change_sheet',
            operation: 'folder',
            index: 0,
            input: inputId(),
            id: sheet.id,
            folder,
            context: { ...capturedFolderContext, focus: 'tree' },
          }),
        );
      });
    }
    if (reply.request === 'rename_sheet' && reply.sheet_draft && reply.snapshot) {
      const sheet = reply.sheet_draft;
      await sheets.open(
        {
          ...context(),
          revision: reply.snapshot.revision,
          sheet: sheet.id,
          view: sheet.view,
          selection: [],
        },
        reply.snapshot,
        sheet.id,
      );
      sheets.focusTitle();
    }
    const newKind = sheetKindForRequest(reply.request);
    if (newKind && this.owner.snapshot())
      await sheets.open(context(), this.owner.snapshot()!, '', newKind);
    if (reply.request === 'sheets' && this.owner.snapshot())
      await sheets.open(context(), this.owner.snapshot()!, paper.id);
    if (reply.request === 'toggle_explorer') shell.panes.toggle('explorer');
    if (reply.request === 'toggle_properties') shell.panes.toggle('properties');
    if (reply.request === 'layout_toggle_ribbon') shell.panes.toggleRibbon();
    if (reply.request === 'layout_drafting') shell.panes.layout('drafting');
    if (reply.request === 'layout_inspecting') shell.panes.layout('inspecting');
    if (reply.request === 'layout_reset') shell.panes.layout('reset');
    if (
      reply.request === 'explorer_pages' ||
      reply.request === 'explorer_electrical' ||
      reply.request === 'template_library_focus'
    )
      shell.panes.show('explorer');
    if (reply.request === 'explorer_pages') explorer.show('pages');
    if (reply.request === 'explorer_electrical') explorer.show('electrical');
    if (reply.request === 'project_catalogue') this.owner.openProjectBrowser();
    if (reply.request === 'palette') this.owner.openPalette();
    if (reply.request === 'profiles' && reply.profiles) profiles.open(context(), reply.profiles);
    if (reply.request === 'metadata' && reply.metadata && reply.project_templates)
      metadata.open(context(), reply.metadata, reply.project_templates);
    if (reply.request === 'defaults' && reply.defaults) defaults.open(context(), reply.defaults);
    if (reply.request === 'save_as' || reply.request === 'open') {
      this.owner.status(
        reply.request === 'open'
          ? 'Choose a project to open…'
          : 'Choose where to save the project…',
      );
      const result = await chooseFile(reply.request === 'save_as');
      if (result) await this.owner.apply(result);
      else this.owner.status(reply.request === 'open' ? 'Open cancelled' : 'Save as cancelled');
    }
  }
  private openPicture() {
    const { templateEditor, pictures } = this.owner.controllers();
    const context = this.owner.context;
    if (templateEditor.active) {
      const target = templateEditor.pictureTarget();
      if (target) pictures.open(target);
      return;
    }
    const snapshot = this.owner.snapshot();
    if (!snapshot) return;
    const captured = { ...context(), focus: 'canvas' };
    const existing =
      this.owner.selection.targets.length === 1 &&
      this.owner.selection.targets[0].kind === 'picture'
        ? snapshot.scene.find(
            (r) =>
              r.target.kind === 'picture' && r.target.id === this.owner.selection.targets[0].id,
          )
        : undefined;
    pictures.open({
      existing: !!existing,
      value: structuredClone(
        existing?.picture ?? {
          bounds: ['0', '0', '40000', '15000'],
          picture: { data: '', mime: 'image/png', fit: 'contain' },
        },
      ),
      save: async (values) => {
        await this.owner.apply(
          await send({
            type: 'edit_picture',
            context: captured,
            id: existing?.target.id ?? null,
            values,
            input: inputId(),
          }),
        );
        this.owner.status('Picture updated · one undo operation');
      },
    });
  }
}
