/** Automatic form validation shares the serial latest-proposal queue used by canvas tools. */
import { PreviewQueue } from './preview-queue';
/** Edits invalidate replies immediately; Apply can drain validation without an extra Preview click. */
export class AutomaticPreview {
  private version = 0;
  private queue: PreviewQueue<number, void>;
  constructor(
    validate: (current: () => boolean) => Promise<void>,
    reject: (error: unknown) => void,
    changed: () => void,
  ) {
    this.queue = new PreviewQueue(
      (version) => validate(() => version === this.version),
      () => {},
      reject,
      changed,
    );
  }
  get busy() {
    return this.queue.busy;
  }
  refresh() {
    this.queue.propose(++this.version);
  }
  /** Invalidate old replies and queued work before composition, cancellation or replacement. */
  reset() {
    this.version++;
    this.queue.reset();
  }
  async drain() {
    await this.queue.drain();
  }
}
