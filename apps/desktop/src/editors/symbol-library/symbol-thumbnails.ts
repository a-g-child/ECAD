/** Revision-keyed vector cache and bounded visible-card rendering; never authoritative data. */
import type { SymbolBody } from '../../bridge/types';
import { paintSymbolPreview, fitSymbolPreview } from '../sheet/symbol-preview-graphic';
export class SymbolThumbnails {
  private cache = new Map<string, SVGSVGElement>();
  private observer: IntersectionObserver;
  private bodies = new Map<Element, SymbolBody>();
  private queue: Element[] = [];
  private visible = new Set<Element>();
  private frame: number | null = null;
  constructor(viewport: HTMLElement) {
    this.observer = new IntersectionObserver(
      (entries) => {
        for (const e of entries) {
          if (e.isIntersecting) {
            this.visible.add(e.target);
            if (!e.target.firstElementChild) this.queue.push(e.target);
          } else {
            this.visible.delete(e.target);
            e.target.replaceChildren();
          }
        }
        this.schedule();
      },
      { root: viewport, rootMargin: '120px' },
    );
    document.fonts?.addEventListener('loadingdone', () => {
      this.cache.clear();
      for (const node of this.visible) {
        node.replaceChildren();
        this.queue.push(node);
      }
      this.schedule();
    });
  }
  reset() {
    this.observer.disconnect();
    this.bodies.clear();
    this.visible.clear();
    this.queue = [];
    if (this.frame !== null) cancelAnimationFrame(this.frame);
    this.frame = null;
  }
  observe(node: HTMLElement, body: SymbolBody) {
    this.bodies.set(node, body);
    this.observer.observe(node);
  }
  private schedule() {
    if (this.frame !== null || !this.queue.length) return;
    this.frame = requestAnimationFrame(() => {
      this.frame = null;
      for (let i = 0; i < 4 && this.queue.length; i++) {
        const node = this.queue.shift()!,
          body = this.bodies.get(node);
        if (!body || !node.isConnected || !this.visible.has(node)) continue;
        let prototype = this.cache.get(body.key);
        if (!prototype) {
          prototype = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
          paintSymbolPreview(prototype, body);
        }
        this.cache.delete(body.key);
        this.cache.set(body.key, prototype);
        while (this.cache.size > 128) this.cache.delete(this.cache.keys().next().value!);
        const svg = prototype.cloneNode(true) as SVGSVGElement;
        svg.dataset.thumbnailRevision = body.key;
        node.replaceChildren(svg);
        fitSymbolPreview(svg);
        prototype.setAttribute('viewBox', svg.getAttribute('viewBox')!);
      }
      this.schedule();
    });
  }
}
