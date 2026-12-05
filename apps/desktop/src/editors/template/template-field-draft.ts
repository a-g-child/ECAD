/** Capture and commit template property proposals independently of navigator/rendering state. */
import type { Context, Reply } from '../../bridge/types';
import { send, inputId, errorText } from '../../bridge/transport';
export class TemplateFieldDraft {
  pending = false;
  private captured: Context | null = null;
  private committing: Promise<void> | null = null;
  constructor(
    private owner: {
      active: () => boolean;
      context: () => Context;
      proposal: () => unknown;
      name: () => string;
      apply: (reply: Reply) => Promise<void>;
      changed: () => void;
      status: (message: string, error?: boolean) => void;
    },
  ) {}
  get working() {
    return !!this.committing;
  }
  reset() {
    this.pending = false;
    this.captured = null;
  }
  mark() {
    if (this.pending) return;
    this.pending = true;
    this.captured = this.owner.context();
    void send({ type: 'template_pending', context: this.captured, input: inputId() }).catch((e) =>
      this.owner.status(errorText(e), true),
    );
    document.title = `● ${this.owner.name()} — Template — ŒCAD`;
    this.owner.changed();
  }
  commit(): Promise<void> {
    if (this.committing) return this.committing;
    if (!this.owner.active() || !this.pending) return Promise.resolve();
    // Close the exact proposal before awaiting anything; a later selection cannot retarget it.
    const context = structuredClone(this.captured ?? this.owner.context());
    const values = structuredClone(this.owner.proposal());
    this.committing = Promise.resolve()
      .then(async () => {
        const reply = await send({
          type: 'template_operation',
          context,
          action: 'template.properties.apply',
          source: null,
          values,
          input: inputId(),
        });
        this.pending = false;
        this.captured = null;
        await this.owner.apply(reply);
      })
      .finally(() => {
        this.committing = null;
        this.owner.changed();
      });
    this.owner.changed();
    return this.committing;
  }
}
