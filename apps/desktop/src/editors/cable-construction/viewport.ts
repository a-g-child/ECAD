/** Workspace camera for schematic SVG previews. Wheel zooms at the pointer, middle-drag pans. */
export class ConstructionCamera {
  private zoom = 1;
  private cx = 0.5;
  private cy = 0.5;
  fit() {
    this.zoom = 1;
    this.cx = this.cy = 0.5;
  }
  attach(svg: SVGSVGElement) {
    const original = svg.viewBox.baseVal,
      width = original.width,
      height = original.height;
    const render = () =>
      svg.setAttribute(
        'viewBox',
        [
          (this.cx - 0.5 / this.zoom) * width,
          (this.cy - 0.5 / this.zoom) * height,
          width / this.zoom,
          height / this.zoom,
        ].join(' '),
      );
    const location = (event: MouseEvent) => {
      const matrix = svg.getScreenCTM();
      return matrix
        ? new DOMPoint(event.clientX, event.clientY).matrixTransform(matrix.inverse())
        : null;
    };
    render();
    svg.addEventListener(
      'wheel',
      (e) => {
        const at = location(e);
        if (!at) return;
        e.preventDefault();
        const old = this.zoom;
        this.zoom = Math.min(8, Math.max(0.5, old * (e.deltaY < 0 ? 1.2 : 1 / 1.2)));
        this.cx = at.x / width + ((this.cx - at.x / width) * old) / this.zoom;
        this.cy = at.y / height + ((this.cy - at.y / height) * old) / this.zoom;
        render();
      },
      { passive: false },
    );
    let drag: DOMPoint | null = null;
    svg.onpointerdown = (e) => {
      if (e.button !== 1) return;
      e.preventDefault();
      drag = location(e);
      svg.setPointerCapture(e.pointerId);
    };
    svg.onpointermove = (e) => {
      if (!drag) return;
      const at = location(e);
      if (!at) return;
      this.cx += (drag.x - at.x) / width;
      this.cy += (drag.y - at.y) / height;
      render();
    };
    svg.onlostpointercapture = () => (drag = null);
  }
}
