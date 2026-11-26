/** Direct manipulation with pointer capture, a screen-space threshold and an awaited final point.
 * Adapters own target selection, coordinates, validated proposals and commands.
 */
export class DragTool<P> {
  private state: {
    pointer: number;
    x: number;
    y: number;
    start: P;
    latest: P;
    ready: Promise<boolean>;
    moved: boolean;
    ending: boolean;
  } | null = null;
  get active() {
    return this.state !== null;
  }
  constructor(
    private surface: SVGSVGElement,
    private options: {
      point: (event: PointerEvent) => P | null;
      begin: (event: PointerEvent) => Promise<boolean>;
      preview: (start: P, end: P) => void;
      finish: (moved: boolean) => Promise<void>;
      cancel: () => void;
      error: (error: unknown) => void;
    },
  ) {
    surface.addEventListener('pointerdown', this.down);
    surface.addEventListener('pointermove', this.move);
    surface.addEventListener('pointerup', this.up);
    surface.addEventListener('pointercancel', this.cancel);
    surface.addEventListener('lostpointercapture', this.lost);
    window.addEventListener('blur', this.cancel);
  }
  private down = (event: PointerEvent) => {
    if (event.button !== 0 || this.state) return;
    const start = this.options.point(event);
    if (!start) return;
    event.preventDefault();
    const state = {
      pointer: event.pointerId,
      x: event.clientX,
      y: event.clientY,
      start,
      latest: start,
      ready: Promise.resolve(false),
      moved: false,
      ending: false,
    };
    this.state = state;
    this.surface.setPointerCapture(event.pointerId);
    state.ready = this.options.begin(event).catch((error) => {
      this.options.error(error);
      return false;
    });
  };
  private move = (event: PointerEvent) => {
    const state = this.state;
    if (!state || state.ending || state.pointer !== event.pointerId) return;
    const end = this.options.point(event);
    if (!end) return;
    state.latest = end;
    state.moved ||= Math.hypot(event.clientX - state.x, event.clientY - state.y) >= 4;
    void state.ready.then((ready) => {
      if (ready && this.state === state && !state.ending && state.moved)
        this.options.preview(state.start, state.latest);
    });
  };
  private up = (event: PointerEvent) => {
    const state = this.state;
    if (!state || state.ending || state.pointer !== event.pointerId) return;
    event.preventDefault();
    state.ending = true;
    state.moved ||= Math.hypot(event.clientX - state.x, event.clientY - state.y) >= 4;
    const end = this.options.point(event);
    void state.ready
      .then(async (ready) => {
        if (this.state !== state) return;
        if (!ready || !end) {
          this.options.cancel();
          return;
        }
        // The release coordinate is authoritative even when hover previews are delayed.
        if (state.moved) this.options.preview(state.start, end);
        await this.options.finish(state.moved);
      })
      .catch((error) => {
        this.options.error(error);
        this.options.cancel();
      })
      .finally(() => {
        if (this.state === state) this.reset();
      });
  };
  private cancel = () => {
    const state = this.state;
    if (!state || state.ending) return;
    this.reset();
    void state.ready.then(() => this.options.cancel());
  };
  private lost = (event: PointerEvent) => {
    if (this.state?.pointer === event.pointerId) this.cancel();
  };
  /** Clear local state after the owning editor has completed or cancelled its proposal. */
  reset() {
    const pointer = this.state?.pointer;
    this.state = null;
    if (pointer != null && this.surface.hasPointerCapture(pointer))
      this.surface.releasePointerCapture(pointer);
  }
}
