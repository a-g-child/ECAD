/** Repeated single-point placement; adapters own coordinates, previews and closed commands. */
export class PointPlacementTool<P> {
  private pointer: number | null = null;
  private closed = false;
  private ending = false;
  constructor(
    private surface: SVGSVGElement,
    private options: {
      point: (event: PointerEvent) => P | null;
      preview: (point: P) => void;
      place: (point: P) => Promise<void>;
      cancel: () => void;
      error: (error: unknown) => void;
    },
  ) {
    surface.addEventListener('pointermove', this.move, true);
    surface.addEventListener('pointerdown', this.down, true);
    surface.addEventListener('pointerup', this.up, true);
    surface.addEventListener('pointercancel', this.cancel, true);
    surface.addEventListener('lostpointercapture', this.lost, true);
    window.addEventListener('blur', this.cancel);
  }
  private move = (event: PointerEvent) => {
    if (this.closed || this.ending) return;
    const point = this.options.point(event);
    if (point) {
      event.stopImmediatePropagation();
      this.options.preview(point);
    }
  };
  private down = (event: PointerEvent) => {
    if (event.button !== 0 || this.closed || this.ending || this.pointer !== null) return;
    event.preventDefault();
    event.stopImmediatePropagation();
    this.pointer = event.pointerId;
    this.surface.setPointerCapture(event.pointerId);
  };
  private up = (event: PointerEvent) => {
    if (this.closed || this.ending || this.pointer !== event.pointerId) return;
    event.preventDefault();
    event.stopImmediatePropagation();
    const point = this.options.point(event);
    if (!point) {
      this.options.cancel();
      return;
    }
    this.ending = true;
    // The release coordinate is proposed before draining; old hover tokens cannot place a pin.
    this.options.preview(point);
    void this.options
      .place(point)
      .catch(this.options.error)
      .finally(() => {
        this.ending = false;
        this.release();
      });
  };
  private release() {
    const pointer = this.pointer;
    this.pointer = null;
    if (pointer !== null && this.surface.hasPointerCapture(pointer))
      this.surface.releasePointerCapture(pointer);
  }
  private cancel = () => {
    if (!this.closed && !this.ending) this.options.cancel();
  };
  private lost = (event: PointerEvent) => {
    if (this.pointer === event.pointerId) this.cancel();
  };
  close() {
    this.closed = true;
    this.release();
    this.surface.removeEventListener('pointermove', this.move, true);
    this.surface.removeEventListener('pointerdown', this.down, true);
    this.surface.removeEventListener('pointerup', this.up, true);
    this.surface.removeEventListener('pointercancel', this.cancel, true);
    this.surface.removeEventListener('lostpointercapture', this.lost, true);
    window.removeEventListener('blur', this.cancel);
  }
}
