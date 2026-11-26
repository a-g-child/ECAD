/** Read-only selected-body preview uses the same stroke, pin and text renderers as the editor. */
import type { SymbolBody } from '../../bridge/types';
import { paintSymbolPreview } from './symbol-preview-graphic';
import { element } from '../../shared/controls/ui';
const ns = 'http://www.w3.org/2000/svg';
export class SymbolBodyPreview {
  readonly root = element('figure', 'symbol-body-preview');
  private svg = document.createElementNS(ns, 'svg');
  private caption = element('figcaption', 'settings-note');
  constructor() {
    this.svg.setAttribute('role', 'img');
    this.svg.setAttribute('aria-label', 'Selected symbol preview');
    this.root.append(this.svg, this.caption);
  }
  render(body: SymbolBody | undefined, existing: boolean, caption?: string) {
    this.svg.replaceChildren();
    if (!body) {
      delete this.root.dataset.symbol;
      this.caption.textContent = 'Choose a symbol to preview it.';
      return;
    }
    paintSymbolPreview(this.svg, body);
    this.caption.textContent =
      caption ??
      `${body.preset ? 'Generic symbol' : body.library ? 'Library symbol' : 'Saved in this project'} · ${existing ? 'additional representation of existing equipment' : 'creates a new device'}`;
    this.root.dataset.symbol = body.key;
  }
}
