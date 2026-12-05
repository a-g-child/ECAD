/** Screen-sized connection feedback around the shared sheet terminal marker. Never intercepts hits. */
import type { WireConnectorRow } from '../../bridge/types';
import { createTargetHint, showTargetHint } from './canvas-target-hint';
export const TERMINAL_RADIUS_MM = 1.25;
/** Ten screen pixels beyond the visible pin radius, expressed in exact query micrometres. */
export function connectorToleranceUm(svg: SVGSVGElement) {
  const matrix = svg.getScreenCTM();
  const scale = Math.max(0.000001, Math.hypot(matrix?.a ?? 1, matrix?.b ?? 0));
  return Math.min(4294967295, Math.round(10000 / scale + TERMINAL_RADIUS_MM * 1000));
}
export class ConnectorHighlight {
  private marker: SVGCircleElement | null = null;
  private caption: HTMLElement;
  constructor(private svg: SVGSVGElement) {
    this.caption = createTargetHint(svg, 'wire-target-hint');
  }
  clear() {
    this.marker?.remove();
    this.marker = null;
    this.caption.hidden = true;
  }
  render(connector: WireConnectorRow | null, started: boolean) {
    this.clear();
    if (!connector) return;
    const matrix = this.svg.getScreenCTM();
    if (!matrix) return;
    const scale = Math.max(0.000001, Math.hypot(matrix.a, matrix.b));
    const marker = document.createElementNS('http://www.w3.org/2000/svg', 'circle');
    marker.setAttribute('cx', String(Number(connector.position[0]) / 1000));
    marker.setAttribute('cy', String(Number(connector.position[1]) / 1000));
    marker.setAttribute('r', String(Math.max(9 / scale, TERMINAL_RADIUS_MM + 4 / scale)));
    marker.classList.add('wire-connector-target');
    marker.dataset.wireConnector = connector.target.id;
    marker.dataset.connectionKind = connector.kind ?? 'terminal';
    marker.classList.toggle('connection-blocked', connector.available === false);
    marker.setAttribute('role', 'img');
    let caption = connector.label;
    if (
      connector.available !== false &&
      ['terminal', 'global_label'].includes(marker.dataset.connectionKind)
    )
      caption = (started ? 'Connect to ' : 'Start at ') + caption;
    marker.setAttribute('aria-label', caption);
    this.svg.append(marker);
    this.marker = marker;
    const position = new DOMPoint(marker.cx.baseVal.value, marker.cy.baseVal.value).matrixTransform(
      matrix,
    );
    showTargetHint(this.svg, this.caption, caption, position, marker.r.baseVal.value * scale + 4);
  }
}
