import {
  LiveDimensions,
  type DimensionShape,
  type DimensionLocks,
} from '../controls/live-dimensions';
/** Shared click–click/drag gesture for visual primitives; adapters own coordinates and commands. */
export interface TwoPointOptions<P> {
  point: (event: PointerEvent) => P | null;
  begin?: (point: P) => void;
  dimensionShape?: DimensionShape;
  parameter?: HTMLSelectElement;
  dimensionPoint?: (point: P) => readonly string[];
  preview: (start: P, end: P, offsets?: DimensionLocks) => void;
  finish: (start: P, end: P) => Promise<boolean>;
  cancel: () => void;
  phase?: (phase: 'finish') => void;
}
export class TwoPointTool<P> {
  private state: {
    start: P;
    pointer: number | null;
    x: number;
    y: number;
    second: boolean;
  } | null = null;
  private dimensions: LiveDimensions | null = null;
  private initialParameter: HTMLElement | null = null;
  private latest: P | null = null;
  private addedTabIndex = false;
  private ending = false;
  private closed = false;
  get start() {
    return this.state?.start ?? null;
  }
  constructor(
    private surface: SVGSVGElement,
    private options: TwoPointOptions<P>,
  ) {
    if (options.dimensionShape === 'polygon' && options.parameter) {
      this.initialParameter = document.createElement('div');
      this.initialParameter.className = 'shape-parameter';
      this.initialParameter.append(options.parameter);
      this.initialParameter.onkeydown = (event) => {
        if (event.key === 'Escape' && !event.isComposing) {
          event.preventDefault();
          event.stopPropagation();
          options.cancel();
        }
      };
      surface.after(this.initialParameter);
    }
    surface.addEventListener('pointerdown', this.down, true);
    surface.addEventListener('pointermove', this.move, true);
    surface.addEventListener('pointerup', this.up, true);
    surface.addEventListener('pointercancel', this.cancel, true);
    surface.addEventListener('lostpointercapture', this.lost, true);
    window.addEventListener('blur', this.cancel);
  }
  private down = (event: PointerEvent) => {
    if (this.closed || this.ending || event.button !== 0 || this.state?.pointer != null) return;
    const point = this.options.point(event);
    if (!point) return;
    event.preventDefault();
    event.stopImmediatePropagation();
    if (this.state) {
      this.state.pointer = event.pointerId;
      this.state.second = true;
    } else {
      this.state = {
        start: point,
        pointer: event.pointerId,
        x: event.clientX,
        y: event.clientY,
        second: false,
      };
      this.options.begin?.(point);
    }
    if (this.options.dimensionPoint && !this.surface.hasAttribute('tabindex')) {
      this.surface.setAttribute('tabindex', '-1');
      this.addedTabIndex = true;
    }
    this.surface.focus();
    this.surface.setPointerCapture(event.pointerId);
    if (this.state.second) this.propose(point);
  };
  private move = (event: PointerEvent) => {
    if (
      !this.state ||
      this.ending ||
      this.closed ||
      (this.state.pointer != null && this.state.pointer !== event.pointerId)
    )
      return;
    const point = this.options.point(event);
    if (point) {
      event.stopImmediatePropagation();
      this.propose(point);
    }
  };
  private up = (event: PointerEvent) => {
    if (!this.state || this.ending || this.closed || this.state.pointer !== event.pointerId) return;
    event.preventDefault();
    event.stopImmediatePropagation();
    const state = this.state;
    const click = !state.second && Math.hypot(event.clientX - state.x, event.clientY - state.y) < 4;
    state.pointer = null;
    if (this.surface.hasPointerCapture(event.pointerId))
      this.surface.releasePointerCapture(event.pointerId);
    if (click) {
      if (this.options.dimensionPoint) {
        this.latest = state.start;
        this.dimensions = new LiveDimensions(
          this.surface,
          event,
          this.options.dimensionShape!,
          () => {
            if (this.latest !== null && !this.ending) this.propose(this.latest);
          },
          () => {
            if (this.latest !== null) this.complete(this.latest, true);
          },
          this.cancel,
          this.options.parameter,
        );
        this.initialParameter?.remove();
        this.dimensions.show(['0', '0']);
      }
      this.options.phase?.('finish');
      return;
    }
    const end = this.options.point(event);
    if (!end) {
      this.options.cancel();
      return;
    }
    this.complete(end);
  };
  showDimensions(start: readonly string[], end: readonly string[]) {
    this.dimensions?.show(start.map((n, i) => String(BigInt(end[i]) - BigInt(n))));
  }
  private propose(end: P) {
    if (!this.state) return false;
    this.latest = end;
    const coords = this.options.dimensionPoint;
    if (coords && this.dimensions) this.showDimensions(coords(this.state.start), coords(end));
    const offsets = this.dimensions?.offsets();
    if (this.dimensions && !offsets) return false;
    this.options.preview(
      this.state.start,
      end,
      offsets?.some((v) => v !== null) ? offsets : undefined,
    );
    return true;
  }
  private complete(end: P, keyboard = false) {
    const state = this.state;
    if (!state || this.ending || this.closed || !this.propose(end)) return;
    this.ending = true;
    void this.options
      .finish(state.start, end)
      .then((accepted) => {
        if (!accepted && !this.closed && !keyboard) this.options.cancel();
      })
      .finally(() => {
        this.ending = false;
      });
  }
  private cancel = () => {
    if (!this.closed && !this.ending) this.options.cancel();
  };
  private lost = (event: PointerEvent) => {
    if (this.state?.pointer === event.pointerId) this.cancel();
  };
  close() {
    this.closed = true;
    this.dimensions?.close();
    this.initialParameter?.remove();
    if (this.addedTabIndex) this.surface.removeAttribute('tabindex');
    const pointer = this.state?.pointer;
    this.state = null;
    this.surface.removeEventListener('pointerdown', this.down, true);
    this.surface.removeEventListener('pointermove', this.move, true);
    this.surface.removeEventListener('pointerup', this.up, true);
    this.surface.removeEventListener('pointercancel', this.cancel, true);
    this.surface.removeEventListener('lostpointercapture', this.lost, true);
    window.removeEventListener('blur', this.cancel);
    if (pointer != null && this.surface.hasPointerCapture(pointer))
      this.surface.releasePointerCapture(pointer);
  }
}
