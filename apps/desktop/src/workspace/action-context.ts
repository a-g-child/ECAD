/** Build exact captured action contexts for sheet and independent definition editors. */
import type { Context, Snapshot, Target } from '../bridge/types';
import type { SymbolEditor } from '../editors/symbol/symbol-editor';
import type { TemplateEditor } from '../editors/template/template-editor';
export function makeActionContext(owner: {
  snapshot: Snapshot;
  focus: string;
  sheet: { id: string; view: string | null };
  selected: Target[];
  routeSegment?: number | null;
  routeSegments?: Record<string, number[]>;
  cableSegments?: Record<string, number[]>;
  symbol: Pick<SymbolEditor, 'selectionContext' | 'selectionsContext'>;
  template: Pick<TemplateEditor, 'selectionContext'>;
}): Context {
  if (owner.snapshot.symbol_editor)
    return {
      revision: owner.snapshot.revision,
      editor: owner.snapshot.symbol_editor.revision,
      symbol_selection: owner.symbol.selectionContext,
      symbol_selections: owner.symbol.selectionsContext,
      selection: [],
      view: null,
      sheet: null,
      focus: owner.focus,
    };
  if (owner.snapshot.template_editor)
    return {
      revision: owner.snapshot.revision,
      editor: owner.snapshot.template_editor.revision,
      template_selection: owner.template.selectionContext,
      selection: [],
      view: null,
      sheet: null,
      focus: owner.focus,
    };
  return {
    revision: owner.snapshot.revision,
    selection: [...owner.selected],
    route_segment: owner.routeSegment ?? null,
    route_segments: owner.routeSegments ?? {},
    cable_segments: owner.cableSegments ?? {},
    view: owner.sheet.view,
    sheet: owner.sheet.id || null,
    focus: !owner.sheet.id && owner.focus === 'canvas' ? 'workspace' : owner.focus,
  };
}
