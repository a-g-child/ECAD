/** Position a non-interactive caption inside the unobstructed drawing area. */
import { visibleCanvasRect } from '../../workspace/canvas-viewport';

export function createTargetHint(svg: SVGSVGElement, className: string) {
  const hint = document.createElement('span');
  hint.className = className;
  hint.hidden = true;
  hint.setAttribute('aria-hidden', 'true');
  svg.after(hint);
  return hint;
}

export function showTargetHint(
  svg: SVGSVGElement,
  hint: HTMLElement,
  caption: string,
  position: { x: number; y: number },
  gap: number,
) {
  const bounds = svg.getBoundingClientRect();
  const safe = visibleCanvasRect(svg);
  const left = bounds.left + safe.x;
  const top = bounds.top + safe.y;
  hint.textContent = caption;
  hint.style.maxWidth = safe.width + 'px';
  hint.hidden = false;
  const size = hint.getBoundingClientRect();
  const x =
    position.x + gap + size.width <= left + safe.width
      ? position.x + gap
      : position.x - gap - size.width;
  hint.style.left = Math.max(left, Math.min(x, left + safe.width - size.width)) + 'px';
  hint.style.top =
    Math.max(top, Math.min(position.y - size.height / 2, top + safe.height - size.height)) + 'px';
}
