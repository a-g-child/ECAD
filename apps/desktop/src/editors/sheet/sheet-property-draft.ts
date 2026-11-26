/** One captured inspector proposal; field mechanics never own persistence or history. */
import type { Context, Reply, Revision } from '../../bridge/types';
import type { PicturePlacement } from '../../shared/controls/picture-controls';
import { errorText, inputId, send } from '../../bridge/transport';

export class SheetPropertyDraft {
  private captured: Context | null = null;
  private rendered: Context | null = null;
  private changes: Record<string, string | null> = {};
  private picture: { id: string; value: PicturePlacement | null } | null = null;
  private registered: Promise<void> | null = null;
  private completing: Promise<boolean> | null = null;
  private interrupted = false;
  importing = false;
  committedRevision: Revision | null = null;
  constructor(
    private owner: {
      apply: (reply: Reply) => Promise<void>;
      refresh: () => Promise<void>;
      changed: () => void;
      status: (message: string, error?: boolean) => void;
      blocked: () => boolean;
    },
  ) {}
  get pending() {
    return !!this.captured;
  }
  get working() {
    return !!this.completing;
  }
  get recovery() {
    return this.interrupted;
  }
  bind(context: Context) {
    if (!this.pending) this.rendered = structuredClone(context);
  }
  recover(context: Context | null) {
    if (!context || this.pending) return;
    this.captured = structuredClone(context);
    this.registered = Promise.resolve();
    this.interrupted = true;
  }
  private begin() {
    if (this.pending) return;
    if (!this.rendered) throw new Error('Inspector is not ready');
    this.captured = structuredClone(this.rendered);
    this.committedRevision = null;
    this.registered = send({
      type: 'inspector_pending',
      context: this.captured,
      pending: true,
      input: inputId(),
    }).then(() => {});
    // Keep the failure recoverable and observed while retaining the exact local input.
    void this.registered.catch((error) => this.owner.status(errorText(error), true));
    this.owner.changed();
  }
  stage(changes: Record<string, string | null>) {
    if (this.working || this.interrupted) return;
    Object.assign(this.changes, changes);
    this.begin();
  }
  stagePicture(id: string, value: PicturePlacement | null) {
    if (this.working || this.interrupted) return;
    this.picture = { id, value: structuredClone(value) };
    this.begin();
  }
  setImporting(active: boolean) {
    this.importing = active;
    this.owner.changed();
  }
  private async ensureRegistered() {
    try {
      await this.registered;
    } catch {
      this.registered = send({
        type: 'inspector_pending',
        context: this.captured,
        pending: true,
        input: inputId(),
      }).then(() => {});
      await this.registered;
    }
  }
  complete(): Promise<boolean> {
    if (this.completing) return this.completing;
    if (!this.pending) return Promise.resolve(true);
    if (this.importing || this.owner.blocked() || this.interrupted) {
      this.owner.status(
        this.interrupted
          ? 'Revert the interrupted sheet properties before continuing.'
          : 'Finish the current field input first.',
        true,
      );
      return Promise.resolve(false);
    }
    const operation = this.commit();
    this.completing = operation;
    this.owner.changed();
    void operation.finally(() => {
      this.completing = null;
      this.owner.changed();
    });
    return operation;
  }
  private async commit() {
    try {
      await this.ensureRegistered();
      const reply = await send({
        type: 'edit_properties',
        context: this.captured,
        changes: { ...this.changes },
        picture: this.picture,
        input: inputId(),
      });
      this.committedRevision = reply.snapshot?.revision ?? null;
      this.clear();
      await this.owner.apply(reply);
      this.owner.status('Property updated · one undo operation');
      return true;
    } catch (error) {
      this.owner.status(errorText(error), true);
      return false;
    }
  }
  async revert() {
    if (!this.pending || this.working || this.importing) return;
    try {
      // A commit can succeed even if its reply is lost. Explicit revert must resolve
      // that ambiguity without replaying the edit or undoing a committed document.
      const current = await send({ type: 'snapshot' });
      const guarded = !!current.snapshot?.inspector_pending;
      if (guarded)
        await send({
          type: 'inspector_pending',
          context: this.captured,
          pending: false,
          input: inputId(),
        });
      this.clear();
      await this.owner.apply(guarded ? await send({ type: 'snapshot' }) : current);
      await this.owner.refresh();
      this.owner.status(
        guarded ? 'Sheet property fields reverted' : 'Sheet fields reset to current document',
      );
    } catch (error) {
      this.owner.status(errorText(error), true);
    }
    this.owner.changed();
  }
  private clear() {
    this.captured = null;
    this.changes = {};
    this.picture = null;
    this.registered = null;
    this.interrupted = false;
  }
}
