/** Adapt existing retained tool controls to titled, non-modal on-canvas panels. */
import { element } from '../shared/controls/ui';
const titles: [string, string][] = [
  ['annotation-bar', 'Place text'],
  ['symbol-bar', 'Place symbol'],
  ['layout-bar', 'Arrange selection'],
  ['path-bar', 'Draw path'],
  ['wire-bar', 'Draw wire'],
  ['route-segment-bar', 'Edit wire segment'],
  ['route-cut-bar', 'Delete wire section'],
];
export function attachCanvasTools(center: HTMLElement) {
  for (const host of center.querySelectorAll<HTMLElement>('.placement-pane')) {
    const prepare = () => {
      for (const bar of host.querySelectorAll<HTMLElement>(':scope > .move-bar')) {
        if (bar.dataset.canvasToolPanel) continue;
        const title =
          titles.find(([name]) => bar.classList.contains(name))?.[1] ?? 'Move precisely';
        bar.dataset.canvasToolPanel = 'true';
        bar.setAttribute('role', 'dialog');
        bar.setAttribute('aria-label', title);
        bar.setAttribute('aria-modal', 'false');
        if (!bar.classList.contains('symbol-bar'))
          bar.prepend(element('strong', 'canvas-tool-title', title));
      }
    };
    prepare();
    // Observe only tool mounts, never the high-frequency SVG scene/preview mutations.
    new MutationObserver(prepare).observe(host, { childList: true });
  }
}
