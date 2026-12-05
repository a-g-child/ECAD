import type { SymbolEditor } from '../editors/symbol/symbol-editor';
/** One owner applies revisioned projections before any reply-triggered UI effects. */
import type { Reply, Snapshot } from '../bridge/types';
import type { Shell } from './shell';
import type { SheetSelection } from '../editors/sheet/sheet-selection';
import type { SheetWorkspace } from '../editors/sheet/sheet-workspace';
import type { DrawingCanvas } from '../canvas';
import type { ProjectExplorer } from '../project-explorer';
import type { TemplateEditor } from '../editors/template/template-editor';
import type { EditorWorkspace } from './editor-workspace';
import type { SheetPropertyDraft } from '../editors/sheet/sheet-property-draft';
import { syncInput } from '../bridge/transport';
import { element } from '../shared/controls/ui';
export class SnapshotReconciler {
  private projection: Snapshot | null = null;
  get current() {
    return this.projection;
  }
  constructor(
    private owner: {
      shell: Shell;
      selection: SheetSelection;
      controllers: () => {
        shell: Shell;
        paper: SheetWorkspace;
        drawing: DrawingCanvas;
        explorer: ProjectExplorer;
        templateEditor: TemplateEditor;
        symbolEditor: SymbolEditor;
        editors: EditorWorkspace;
        propertyDraft: SheetPropertyDraft;
      };
      resetSequence: () => void;
      clearTools: () => void;
      controls: () => void;
      action: (id: string) => void;
    },
  ) {}
  async apply(reply: Reply): Promise<boolean> {
    const shell = this.owner.shell;
    const pane =
      reply.request === 'toggle_explorer'
        ? 'explorer'
        : reply.request === 'toggle_properties'
          ? 'properties'
          : null;
    if (
      pane &&
      reply.snapshot &&
      this.current &&
      JSON.stringify([
        this.current.revision,
        this.current.template_editor?.revision,
        this.current.symbol_editor?.revision,
      ]) ===
        JSON.stringify([
          reply.snapshot.revision,
          reply.snapshot.template_editor?.revision,
          reply.snapshot.symbol_editor?.revision,
        ])
    ) {
      // Visibility requests retain mounted controls, uncommitted text and scroll/selection state.
      this.projection = reply.snapshot;
      syncInput(this.current.next_input);
      shell.panes.toggle(pane);
      return true;
    }
    if (reply.snapshot) {
      const next = reply.snapshot;
      const {
        shell,
        paper,
        drawing,
        explorer,
        templateEditor,
        symbolEditor,
        editors,
        propertyDraft,
      } = this.owner.controllers();
      const changed =
        this.current &&
        (this.current.revision.epoch !== next.revision.epoch ||
          this.current.revision.sequence !== next.revision.sequence);
      if (
        changed &&
        !reply.report &&
        !reply.diagnostics &&
        !shell.reportPane.hidden &&
        shell.reportPane.dataset.report !== 'trace'
      ) {
        const diagnostics = shell.reportPane.dataset.report === 'diagnostics';
        const label = diagnostics ? 'diagnostics' : 'connection table';
        const note = element(
          'p',
          'inspector-note',
          `The document changed. Refresh ${label} to show current values.`,
        );
        const refresh = element('button', 'plain', `Refresh ${label}`);
        refresh.addEventListener(
          'click',
          () => void this.owner.action(diagnostics ? 'reports.diagnostics' : 'reports.connections'),
        );
        shell.reportBody.replaceChildren(note, refresh);
      }
      syncInput(next.next_input);
      const replaced = this.current?.revision.epoch !== next.revision.epoch;
      if (
        replaced ||
        this.current?.template_editor?.revision.epoch !== next.template_editor?.revision.epoch ||
        this.current?.symbol_editor?.revision.epoch !== next.symbol_editor?.revision.epoch
      )
        this.owner.resetSequence();
      this.projection = next;
      if (changed) {
        this.owner.clearTools();
      }
      this.owner.selection.reconcile(next, replaced);
      // Expose the destination before SVG projection measures text and viewport bounds.
      shell.surfaces.activate(
        next.symbol_editor ? 'symbol' : next.template_editor ? 'template' : 'sheet',
      );
      const sheetChanged = paper.update(next, replaced);
      const recovered =
        next.inspector_pending && !propertyDraft.pending ? next.inspector_pending : null;
      if (recovered) {
        propertyDraft.recover(recovered);
        if (recovered.sheet) paper.show(recovered.sheet);
      }
      this.owner.selection.scope(sheetChanged, !!next.inspector_pending, recovered?.selection);
      shell.title.textContent = `${next.name}${next.dirty ? '  •' : ''}`;
      shell.title.title =
        next.path ?? 'Built-in demonstration. Save as to create your own project.';
      document.title = `${next.dirty ? '● ' : ''}${next.name} — ŒCAD`;
      drawing.setSelection(this.owner.selection.targets, !changed && !sheetChanged);
      explorer.update(next, this.owner.selection.targets, paper.id, replaced);
      templateEditor.update(next.template_editor, !!next.template_tab);
      symbolEditor.update(next.symbol_editor, next.symbol_tabs);
      editors.update(next);
      this.owner.controls();
      if (!next.symbol_editor) await this.owner.selection.inspect();
    }
    return false;
  }
}
