/** One UI operation lock, error recovery and registry dispatch for native/browser surfaces. */
import type { Context, Reply } from '../bridge/types';
import { errorText, inputId, send } from '../bridge/transport';
export class WorkspaceOperations {
  private working = false;
  get busy() {
    return this.working;
  }
  constructor(
    private owner: {
      apply: (reply: Reply) => Promise<void>;
      changed: () => void;
      status: (text: string, error?: boolean) => void;
      flush: () => Promise<void>;
    },
  ) {}
  async run(operation: () => Promise<void>) {
    if (this.working) return;
    this.working = true;
    this.owner.changed();
    try {
      await operation();
    } catch (error) {
      if (
        error &&
        typeof error === 'object' &&
        'code' in error &&
        ['stale', 'replayed'].includes(String(error.code))
      ) {
        try {
          await this.owner.apply(await send({ type: 'snapshot' }));
        } catch {
          /* Preserve the original failure. */
        }
      }
      this.owner.status(errorText(error), true);
    } finally {
      this.working = false;
      this.owner.changed();
      await this.owner.flush();
    }
  }
  async dispatch(id: string, context: Context) {
    const reply = await send({ type: 'action', context, action: id, input: inputId() });
    await this.owner.apply(reply);
    // Direct proposal effects report their own outcome, including meaningful consequences.
    if (!reply.message && !reply.request && !reply.route_cut && !reply.ownership)
      this.owner.status(
        id === 'document.undo'
          ? 'Undo complete'
          : id === 'document.redo'
            ? 'Redo complete'
            : 'Ready',
      );
  }
}
