/** Resize the shared editor pane without intercepting gestures on the drawing. */
import { element } from '../shared/controls/ui';
import { paneLimits, type Pane } from './layout-preferences';

export function paneSeparator(
  kind: Pane,
  pane: HTMLElement,
  save: (width: number) => void,
  preview: (width: number) => void,
) {
  const handle = element('div', 'pane-separator');
  const { min, max } = paneLimits[kind];
  const direction = kind === 'explorer' ? 1 : -1;
  handle.tabIndex = 0;
  handle.title = `Resize ${kind} pane`;
  handle.setAttribute('role', 'separator');
  handle.setAttribute('aria-label', handle.title);
  handle.setAttribute('aria-orientation', 'vertical');
  handle.setAttribute('aria-controls', pane.id);
  handle.setAttribute('aria-valuemin', String(min));
  handle.setAttribute('aria-valuemax', String(max));
  const clamp = (width: number) => Math.max(min, Math.min(max, Math.round(width)));
  let drag: { pointer: number; x: number; width: number } | null = null;
  handle.onpointerdown = (event) => {
    if (drag || event.button !== 0) return;
    handle.focus();
    handle.setPointerCapture(event.pointerId);
    drag = { pointer: event.pointerId, x: event.clientX, width: pane.offsetWidth };
    event.preventDefault();
  };
  const dragWidth = (x: number, start: { x: number; width: number }) =>
    clamp(start.width + direction * (x - start.x));
  handle.onpointermove = (event) => {
    if (!drag || drag.pointer !== event.pointerId) return;
    const width = dragWidth(event.clientX, drag);
    preview(width);
    handle.setAttribute('aria-valuenow', String(width));
  };
  handle.onpointerup = (event) => {
    if (!drag || drag.pointer !== event.pointerId) return;
    const width = dragWidth(event.clientX, drag);
    drag = null;
    save(width);
  };
  handle.onlostpointercapture = () => {
    if (!drag) return;
    preview(drag.width);
    handle.setAttribute('aria-valuenow', String(drag.width));
    drag = null;
  };
  handle.onkeydown = (event) => {
    if (drag || event.altKey || event.metaKey || event.ctrlKey || event.shiftKey) return;
    const step = 8 * direction;
    const sizes: Record<string, number> = {
      ArrowLeft: pane.offsetWidth - step,
      ArrowRight: pane.offsetWidth + step,
      Home: min,
      End: max,
    };
    if (!Object.hasOwn(sizes, event.key)) return;
    event.preventDefault();
    event.stopPropagation();
    save(clamp(sizes[event.key]));
  };
  return handle;
}
