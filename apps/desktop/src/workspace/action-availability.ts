/** One availability policy for menus, ribbons and command search; the core remains authoritative. */
import type { Snapshot, Target } from '../bridge/types';
import { keyOf } from '../bridge/types';
import { layoutActions } from './action-controls';
export class ActionAvailability {
  constructor(
    private owner: {
      snapshot: () => Snapshot | null;
      composing: () => boolean;
      view: () => string | null;
      sheet: () => string;
      gesture: () => boolean;
      symbolEnabled: (id: string, enabled: boolean) => boolean;
      templateEnabled: (id: string, enabled: boolean) => boolean;
      drawingEnabled: (id: string, enabled: boolean) => boolean;
      targets: () => Target[];
      objectViews: () => ReadonlyMap<string, string | null>;
      native: boolean;
      navigation: (id: string) => boolean;
    },
  ) {}
  enabled(id: string, enabled: boolean) {
    const snapshot = this.owner.snapshot();
    if (['hierarchy.back', 'workspace.camera_views'].includes(id))
      return enabled && this.owner.navigation(id);
    if (
      (id.startsWith('workspace.layout.') || id === 'workspace.appearance') &&
      this.owner.composing()
    )
      return false;
    if (id.startsWith('drawing.grid.'))
      return (
        !!snapshot &&
        (!!snapshot.template_editor || !!snapshot.symbol_editor || !!this.owner.view())
      );
    if (
      id.startsWith('selection.') &&
      id !== 'selection.properties' &&
      (snapshot?.symbol_editor || snapshot?.template_editor)
    )
      return false;
    if (snapshot?.symbol_editor) return this.owner.symbolEnabled(id, enabled);
    if (snapshot?.template_editor) return this.owner.templateEnabled(id, enabled);
    if (
      [
        'drawing.selection.delete',
        'drawing.selection.remove_from_drawing',
        'drawing.route.edit_segment',
        'drawing.selection.copy',
        'drawing.selection.paste',
        'drawing.connection.convert',
        'drawing.symbol.update',
        'drawing.conductor.termination',
        'project.wires.number',
        'project.subsystems.make_local',
        'project.subsystems.forget_ancestry',
        'drawing.selection.other',
        'selection.find_in_explorer',
        'selection.locate_on_drawing',
        'reports.trace',
        'reports.continuity',
      ].includes(id)
    )
      return this.owner.drawingEnabled(id, false);
    if (id === 'drawing.folder.new' || id === 'drawing.folder.remove')
      return enabled && !this.owner.gesture();
    if (id === 'drawing.sheet.paste')
      return (
        enabled && !!snapshot?.actions.find((a) => a.id === id)?.enabled && !this.owner.gesture()
      );
    if (
      id === 'drawing.sheet.folder' ||
      id === 'drawing.sheet.delete' ||
      id === 'drawing.sheet.rename' ||
      id === 'drawing.sheet.duplicate'
    )
      return enabled && !!this.owner.sheet() && !this.owner.gesture();
    if (!enabled || (id === 'document.open' && !this.owner.native)) return false;
    if (
      !this.owner.view() &&
      id.startsWith('drawing.') &&
      !['drawing.sheets.edit', 'drawing.styles.edit', 'drawing.view.fit'].includes(id) &&
      !id.startsWith('drawing.sheet.new_')
    )
      return false;
    if (id.startsWith('drawing.grid.') && !this.owner.view()) return false;
    if (id === 'drawing.view.fit' && !this.owner.sheet()) return false;
    if (id.startsWith('workspace.explorer.') && this.owner.gesture()) return false;
    if (id === 'selection.properties') return this.owner.targets().length > 0;
    if (
      ['drawing.selection.rotate', 'drawing.selection.mirror'].includes(id) &&
      this.owner
        .targets()
        .some(
          (t) => t.kind === 'picture' || (id === 'drawing.selection.rotate' && t.kind === 'symbol'),
        )
    )
      return false;
    if (layoutActions.has(id))
      return (
        this.owner.drawingEnabled(id, true) &&
        this.owner.targets().length >= (id === 'drawing.selection.distribute' ? 3 : 1) &&
        this.owner
          .targets()
          .every(
            (t) =>
              ['anchor', 'label', 'polyline', 'picture', 'symbol', 'route'].includes(t.kind) &&
              this.owner.objectViews().get(keyOf(t)) === this.owner.view(),
          )
      );
    return true;
  }
}
