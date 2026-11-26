/** Shared compact navigation beside editor pills; authoritative return steps use the existing dispatcher. */
import type { Context, Reply, Snapshot } from '../bridge/types';
import type { Shell } from './shell';
import { element } from '../shared/controls/ui';
import { send, inputId, errorText } from '../bridge/transport';
import { hierarchyTrail } from './hierarchy-trail';
import { NamedViewsDialog } from './named-views-dialog';
import type { EditorCameras } from './editor-cameras';
export class WorkspaceNavigation {
  private root = element('div', 'workspace-navigation');
  private back = element('button', 'plain', '‹');
  private trail = element('nav', 'hierarchy-trail');
  private views = element('button', 'plain', 'Views');
  private dialog: NamedViewsDialog;
  private signature = '';
  get active() {
    return this.dialog.active;
  }
  constructor(
    private owner: {
      shell: Shell;
      snapshot: () => Snapshot | null;
      context: () => Context;
      blocked: () => boolean;
      busy: () => boolean;
      protectedInput: () => boolean;
      run: (operation: () => Promise<void>) => Promise<void>;
      apply: (r: Reply) => Promise<void>;
      status: (m: string, e?: boolean) => void;
      changed: () => void;
      action: (id: string, context: Context) => void;
      cameras: EditorCameras;
    },
  ) {
    this.trail.setAttribute('aria-label', 'Hierarchy navigation trail');
    this.back.setAttribute('aria-label', 'Back through hierarchy');
    this.back.title = 'Return through actual visited sheets';
    this.views.dataset.action = 'workspace.camera_views';
    this.views.setAttribute('aria-label', 'Named views');
    this.root.append(this.back, this.trail, this.views);
    owner.shell.editorTabs.after(this.root);
    this.back.addEventListener('click', () => void this.returnTo(1));
    this.views.addEventListener('click', () =>
      owner.action('workspace.camera_views', structuredClone(owner.context())),
    );
    this.dialog = new NamedViewsDialog(owner);
  }
  canOpen() {
    const s = this.owner.snapshot();
    return (
      !!s &&
      !this.active &&
      !this.owner.busy() &&
      !this.owner.protectedInput() &&
      !!this.owner.cameras.capture(s)
    );
  }
  canBack() {
    const s = this.owner.snapshot();
    return (
      !!s &&
      !this.active &&
      !s.template_editor &&
      !s.symbol_editor &&
      !this.owner.busy() &&
      !this.owner.protectedInput() &&
      hierarchyTrail(s, this.owner.context().sheet ?? '').length > 1
    );
  }
  openViews() {
    this.dialog.open();
  }
  sync() {
    this.dialog.sync();
    const snapshot = this.owner.snapshot();
    const rows =
      snapshot && !snapshot.template_editor && !snapshot.symbol_editor
        ? hierarchyTrail(snapshot, this.owner.context().sheet ?? '')
        : [];
    const disabled = this.owner.blocked(),
      signature = JSON.stringify([snapshot?.project_handle, snapshot?.revision, rows, disabled]);
    this.views.disabled = !this.canOpen();
    this.back.hidden = this.trail.hidden = !rows.length;
    this.back.disabled = !this.canBack();
    if (signature === this.signature) return;
    this.signature = signature;
    this.trail.replaceChildren();
    for (const row of rows) {
      const b = element('button', 'plain', row.label);
      b.title = row.label;
      b.disabled = disabled || !row.steps;
      if (!row.steps) b.setAttribute('aria-current', 'page');
      const captured = structuredClone({
        project: snapshot!.project_handle,
        context: this.owner.context(),
        history: snapshot!.hierarchy_trail,
      });
      b.addEventListener('click', () => void this.returnTo(row.steps, captured));
      this.trail.append(b);
    }
  }
  private async returnTo(
    count: number,
    captured?: { project: string; context: Context; history: Snapshot['hierarchy_trail'] },
  ) {
    const snapshot = this.owner.snapshot();
    if (
      !snapshot ||
      this.owner.blocked() ||
      !this.canBack() ||
      !Number.isSafeInteger(count) ||
      count < 1
    )
      return;
    const start = captured ?? {
      project: snapshot.project_handle,
      context: structuredClone(this.owner.context()),
      history: structuredClone(snapshot.hierarchy_trail),
    };
    const path = hierarchyTrail(
      { ...snapshot, hierarchy_trail: start.history },
      start.context.sheet ?? '',
    );
    const same = (expectedSheet: string) => {
      const s = this.owner.snapshot(),
        c = this.owner.context();
      return (
        !!s &&
        s.project_handle === start.project &&
        JSON.stringify(s.revision) === JSON.stringify(start.context.revision) &&
        c.sheet === expectedSheet &&
        !s.template_editor &&
        !s.symbol_editor &&
        !this.owner.protectedInput()
      );
    };
    if (
      count >= path.length ||
      !same(start.context.sheet ?? '') ||
      JSON.stringify(snapshot.hierarchy_trail) !== JSON.stringify(start.history)
    )
      return;
    await this.owner.run(async () => {
      try {
        for (let step = 0; step < count; step++) {
          const current = path[path.length - 1 - step];
          if (!same(current.id))
            throw new Error('The workspace changed. Open hierarchy navigation again.');
          const sheet = this.owner.snapshot()!.sheets.find((s) => s.id === current.id);
          if (!sheet) throw new Error('The return sheet no longer exists.');
          await this.owner.apply(
            await send({
              type: 'action',
              action: 'hierarchy.back',
              context: {
                ...start.context,
                sheet: current.id,
                view: sheet.view,
                focus: 'workspace',
                selection: [],
              },
              input: inputId(),
            }),
          );
        }
      } catch (e) {
        this.owner.status(errorText(e), true);
      }
    });
  }
}
