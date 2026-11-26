/** Camera changes use the rendered SVG scale, including any viewBox letterboxing. */
export function wheelCamera(svg: SVGSVGElement, box: number[], event: WheelEvent) {
  const matrix = svg.getScreenCTM();
  if (!matrix || !matrix.a || !matrix.d) return null;
  const unit =
    event.deltaMode === WheelEvent.DOM_DELTA_LINE
      ? 16
      : event.deltaMode === WheelEvent.DOM_DELTA_PAGE
        ? svg.getBoundingClientRect().height
        : 1;
  const dx = event.deltaX * unit,
    dy = event.deltaY * unit;
  const [x, y, width, height] = box;
  if (event.shiftKey) return [x + (dx || dy) / matrix.a, y, width, height];
  if (event.ctrlKey) return [x, y + (dy || dx) / matrix.d, width, height];
  if (!dy) return null;
  const anchor = new DOMPoint(event.clientX, event.clientY).matrixTransform(matrix.inverse());
  const factor = Math.exp(Math.max(-1, Math.min(1, dy * 0.0015)));
  const nextWidth = Math.min(100000, Math.max(2, width * factor));
  const scale = nextWidth / width;
  return [
    anchor.x + (x - anchor.x) * scale,
    anchor.y + (y - anchor.y) * scale,
    nextWidth,
    height * scale,
  ];
}

/** Install navigation before editing gestures so a middle drag cannot place or select artwork. */
export function installCanvasNavigation(
  svg: SVGSVGElement,
  box: () => number[],
  set: (box: number[]) => void,
  busy: () => boolean,
) {
  let pan: { id: number; x: number; y: number; box: number[]; matrix: DOMMatrix } | null = null;
  svg.addEventListener(
    'wheel',
    (event) => {
      event.preventDefault();
      if (busy() || pan || event.buttons) return;
      const next = wheelCamera(svg, box(), event);
      if (next) set(next);
    },
    { passive: false },
  );
  svg.addEventListener(
    'pointerdown',
    (event) => {
      if (event.button !== 1 || event.buttons !== 4 || busy() || pan) return;
      const matrix = svg.getScreenCTM();
      if (!matrix) return;
      event.preventDefault();
      event.stopImmediatePropagation();
      pan = { id: event.pointerId, x: event.clientX, y: event.clientY, box: box(), matrix };
      svg.setPointerCapture(event.pointerId);
    },
    true,
  );
  svg.addEventListener(
    'pointermove',
    (event) => {
      if (pan?.id !== event.pointerId || !pan) return;
      event.stopImmediatePropagation();
      const [x, y, width, height] = pan.box;
      set([
        x - (event.clientX - pan.x) / pan.matrix.a,
        y - (event.clientY - pan.y) / pan.matrix.d,
        width,
        height,
      ]);
    },
    true,
  );
  const end = (event: PointerEvent) => {
    if (pan?.id !== event.pointerId) return;
    event.stopImmediatePropagation();
    pan = null;
    if (svg.hasPointerCapture(event.pointerId)) svg.releasePointerCapture(event.pointerId);
  };
  for (const type of ['pointerup', 'pointercancel', 'lostpointercapture'] as const)
    svg.addEventListener(type, end, true);
}
