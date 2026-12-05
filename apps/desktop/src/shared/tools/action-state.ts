/** Captured read-only registry queries; old responses cannot enable a newer editor selection. */
import type { Context } from '../../bridge/types';
import { send } from '../../bridge/transport';
export class CapturedActionState {
  private key = '';
  private states: Record<string, boolean> = {};
  private reasons: Record<string, string | null> = {};
  constructor(
    private changed: () => void,
    private request: 'template_actions' | 'symbol_actions' | 'drawing_actions',
    private ids: string[],
  ) {}
  enabled(id: string, fallback: boolean) {
    return this.ids.includes(id) ? (this.states[id] ?? false) : fallback;
  }
  reason(id: string, fallback: string | null) {
    return this.ids.includes(id) && Object.hasOwn(this.reasons, id) ? this.reasons[id] : fallback;
  }
  refresh(context: Context, pending: boolean, clipboardReady = false) {
    const query = { ...context, focus: 'canvas' };
    const key = JSON.stringify([query, pending, clipboardReady]);
    if (this.key === key) return;
    this.key = key;
    this.states = {};
    this.reasons = {};
    this.changed();
    if (pending) return;
    void send({ type: this.request, context: query })
      .then((reply) => {
        if (this.key !== key) return;
        this.states = reply[this.request] ?? {};
        this.reasons =
          this.request === 'drawing_actions' ? (reply.drawing_action_reasons ?? {}) : {};
        this.changed();
      })
      .catch(() => {
        /* A changed revision or selection will query again. */
      });
  }
}
