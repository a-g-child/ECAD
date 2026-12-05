/** Sheet-local target ownership, guarded navigation and revision-captured inspector reads. */
import type { Context, PropertyRow, Snapshot, Target } from '../../bridge/types';
import { keyOf } from '../../bridge/types';
import { send, errorText } from '../../bridge/transport';

export class SheetSelection {
  private selected: Target[] = [];
  private views = new Map<string, string | null>();
  private inspectionSequence = 0;
  private selectionRequest = 0;
  constructor(
    private owner: {
      snapshot: () => Snapshot | null;
      context: () => Context;
      view: () => string | null;
      locked: () => boolean;
      pending: () => boolean;
      prepare: () => Promise<boolean>;
      openSheet: (id: string, captured?: Context) => Promise<boolean>;
      focusCanvas: () => void;
      located: (target: Target, onSheet: boolean) => void;
      changed: () => void;
      render: (rows: PropertyRow[]) => void;
      status: (message: string, error?: boolean) => void;
    },
  ) {}
  get targets() {
    return this.selected;
  }
  get objectViews(): ReadonlyMap<string, string | null> {
    return this.views;
  }
  reconcile(snapshot: Snapshot, replaced: boolean) {
    if (replaced) {
      this.selected = [];
      this.inspectionSequence++;
    }
    this.views = new Map(snapshot.objects.map((row) => [keyOf(row.target), row.view]));
    for (const row of snapshot.scene) {
      if (row.target.kind === 'object_label') this.views.set(keyOf(row.target), row.view);
    }
    this.selected = this.selected.filter((target) => this.views.has(keyOf(target)));
  }
  scope(sheetChanged: boolean, pending: boolean, recovery?: Target[]) {
    if (recovery) this.selected = recovery;
    this.selected =
      sheetChanged && !pending
        ? []
        : this.selected.filter(
            (target) =>
              !this.views.get(keyOf(target)) || this.views.get(keyOf(target)) === this.owner.view(),
          );
  }
  restore(targets: Target[]) {
    this.selected = targets.filter(
      (target) =>
        this.views.has(keyOf(target)) &&
        (!this.views.get(keyOf(target)) || this.views.get(keyOf(target)) === this.owner.view()),
    );
    this.owner.changed();
  }
  /** Guard report navigation; trace links can refuse pending fields instead of completing them. */
  async locate(
    target: Target,
    sheet: string | null,
    revision: Snapshot['revision'],
    preservePending = false,
  ) {
    const staleMessage = preservePending
      ? 'The document or pending input changed. Refresh the trace before navigating.'
      : 'The document changed. Refresh diagnostics before navigating.';
    const current = () => {
      const snapshot = this.owner.snapshot();
      return (
        snapshot &&
        !(preservePending && (this.owner.pending() || this.owner.locked())) &&
        !snapshot.template_editor &&
        !snapshot.symbol_editor &&
        JSON.stringify(snapshot.revision) === JSON.stringify(revision)
      );
    };
    if (this.owner.locked()) return;
    const request = ++this.selectionRequest;
    try {
      if (!current() || (!preservePending && !(await this.owner.prepare())) || !current())
        throw new Error(staleMessage);
      if (request !== this.selectionRequest) return;
      const context = {
        ...this.owner.context(),
        revision,
        selection: [target],
        focus: 'workspace' as const,
      };
      // The real core validates identity/revision before any local selection changes.
      await send({ type: 'inspect', context });
      if (!current()) throw new Error(staleMessage);
      if (request !== this.selectionRequest) return;
      if (sheet && !(await this.owner.openSheet(sheet, preservePending ? context : undefined)))
        return;
      if (request !== this.selectionRequest) return;
      if (!current()) throw new Error(staleMessage);
      this.selected = [target];
      this.owner.changed();
      this.owner.located(target, !!sheet);
      this.owner.focusCanvas();
    } catch (error) {
      this.owner.status(error instanceof Error ? error.message : String(error), true);
    }
  }
  /** Capture a diagnostic's real electrical target without changing selection or rebasing its revision. */
  async diagnosticContext(target: Target, revision: Snapshot['revision']): Promise<Context | null> {
    if (this.owner.locked()) return null;
    const request = ++this.selectionRequest;
    const current = () => {
      const snapshot = this.owner.snapshot();
      return (
        snapshot &&
        !snapshot.template_editor &&
        !snapshot.symbol_editor &&
        JSON.stringify(snapshot.revision) === JSON.stringify(revision) &&
        request === this.selectionRequest
      );
    };
    try {
      if (!current() || !(await this.owner.prepare()) || !current())
        throw new Error('The document changed. Refresh diagnostics before opening a review.');
      const captured: Context = {
        ...this.owner.context(),
        revision,
        selection: [target],
        view: null,
        sheet: null,
        focus: 'workspace',
      };
      await send({ type: 'inspect', context: captured });
      if (!current() || this.owner.locked())
        throw new Error('The document changed. Refresh diagnostics before opening a review.');
      return captured;
    } catch (error) {
      this.owner.status(`Refresh diagnostics before opening a review. ${errorText(error)}`, true);
      return null;
    }
  }
  async inspect() {
    const snapshot = this.owner.snapshot();
    if (!snapshot || snapshot.template_editor) return;
    const serial = ++this.inspectionSequence;
    const captured = this.owner.context();
    const reply = await send({ type: 'inspect', context: captured });
    if (serial === this.inspectionSequence && reply.properties) this.owner.render(reply.properties);
  }
  async choose(target: Target | null, add: boolean, canvas = false) {
    const snapshot = this.owner.snapshot();
    if (!snapshot || this.owner.locked()) return;
    const request = ++this.selectionRequest;
    if (
      this.owner.pending() &&
      (!(await this.owner.prepare()) || request !== this.selectionRequest)
    )
      return;
    if (canvas) this.owner.focusCanvas();
    if (!target) {
      if (!add) this.selected = [];
    } else {
      const row = this.owner.snapshot()?.objects.find((row) => keyOf(row.target) === keyOf(target));
      if (row?.view && row.view !== this.owner.view()) {
        const sheet = this.owner.snapshot()?.sheets.find((sheet) => sheet.view === row.view);
        if (!sheet) {
          this.owner.status(
            'This view has no sheet. Use Sheets and paper to review and attach it.',
            true,
          );
          return;
        }
        if (!(await this.owner.openSheet(sheet.id))) return;
      }
      const existing = this.selected.some((item) => keyOf(item) === keyOf(target));
      this.selected = add
        ? existing
          ? this.selected.filter((item) => keyOf(item) !== keyOf(target))
          : [...this.selected, target]
        : [target];
    }
    this.owner.changed();
  }
  /** Accept one closed picker choice. Add is a union, never the toggle used by Shift-click. */
  async pick(target: Target, add: boolean, expected: Context, baseline: Target[]) {
    const snapshot = this.owner.snapshot();
    if (!snapshot || this.owner.locked() || this.owner.pending()) return;
    const current = this.owner.context();
    const signature = (context: Context) =>
      JSON.stringify([
        context.revision,
        context.view,
        context.sheet ?? null,
        context.selection.map(keyOf).sort(),
      ]);
    const rows = new Map(snapshot.objects.map((row) => [keyOf(row.target), row]));
    const drawing = rows.get(keyOf(target));
    if (
      signature(current) !== signature(expected) ||
      !drawing?.view ||
      drawing.view !== this.owner.view() ||
      !snapshot.scene.some(
        (row) => keyOf(row.target) === keyOf(target) && row.view === this.owner.view(),
      ) ||
      (add &&
        baseline.some((item) => {
          const row = rows.get(keyOf(item));
          return !row || (!!row.view && row.view !== this.owner.view());
        }))
    ) {
      this.owner.status('The selection or document changed. Open Select other again.', true);
      return;
    }
    const targets = [
      ...new Map(
        (add ? [...baseline, target] : [target]).map((item) => [keyOf(item), item]),
      ).values(),
    ];
    const request = ++this.selectionRequest;
    try {
      // Validate the closed identity set at its original revision; never complete pending fields.
      await send({
        type: 'inspect',
        context: { ...expected, selection: targets, focus: 'canvas' },
      });
      if (
        request !== this.selectionRequest ||
        this.owner.locked() ||
        this.owner.pending() ||
        signature(this.owner.context()) !== signature(expected)
      )
        return;
      await this.selectMany(targets, false);
      this.owner.focusCanvas();
    } catch (error) {
      this.owner.status(`Open Select other again. ${errorText(error)}`, true);
    }
  }
  async selectMany(targets: Target[], add: boolean) {
    if (!this.owner.snapshot() || this.owner.locked()) return;
    const request = ++this.selectionRequest;
    if (
      this.owner.pending() &&
      (!(await this.owner.prepare()) || request !== this.selectionRequest)
    )
      return;
    this.selected = [
      ...new Map(
        (add ? [...this.selected, ...targets] : targets).map((target) => [keyOf(target), target]),
      ).values(),
    ];
    this.owner.changed();
  }
}
