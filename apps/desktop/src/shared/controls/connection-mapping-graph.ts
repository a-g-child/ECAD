/** Interactive endpoint graph. Screen coordinates are transient; only typed endpoint keys are saved. */
import { element } from './ui';
import { paintSymbolPreview } from '../../editors/sheet/symbol-preview-graphic';
import type { SymbolBody } from '../../bridge/types';
export interface MappingEndpoint {
  id: string;
  label: string;
  detail?: string;
}
export interface MappingGraphOptions {
  showPreviews?: boolean;
  left?: MappingEndpoint[];
  leftTitle?: string;
  rightTitle?: string;
  leftLabel?: string;
  rightLabel?: string;
  removeLabel?: string;
  previewEndpoints?: Map<string, string>;
  rightReadOnly?: boolean;
}
export class ConnectionMappingGraph {
  readonly root = element('div', 'part-mapping-graph');
  private symbol = element('div', 'part-mapping-side');
  private part = element('div', 'part-mapping-side');
  private paths = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
  private selected: { side: string; id: string } | null = null;
  private links = new Map<string, string>();
  private drag: { side: string; id: string } | null = null;
  private disabled = false;
  private options: MappingGraphOptions = {};
  private frame = 0;
  constructor(private changed: (pin: string, connection: string | null) => void) {
    this.paths.classList.add('part-mapping-links');
    this.paths.setAttribute('aria-hidden', 'true');
    this.root.append(this.paths, this.symbol, this.part);
    new ResizeObserver(() => this.paint()).observe(this.root);
    this.root.addEventListener('scroll', () => this.paint(), true);
    this.root.addEventListener('pointerdown', (event) => {
      if (this.disabled || event.button !== 0) return;
      const target = (event.target as Element).closest<HTMLElement>('[data-map-side]');
      if (!target || target.matches(':disabled')) return;
      this.drag = { side: target.dataset.mapSide!, id: target.dataset.mapId! };
      target.focus();
    });
    this.root.addEventListener('pointerup', (event) => {
      if (this.disabled || !this.drag) return;
      const target = document
        .elementFromPoint(event.clientX, event.clientY)
        ?.closest<HTMLElement>('[data-map-side]');
      if (target && target.dataset.mapSide !== this.drag.side) {
        this.selected = this.drag;
        this.connect(target.dataset.mapSide!, target.dataset.mapId!);
        event.preventDefault();
      }
      this.drag = null;
    });
  }
  private connect(side: string, id: string) {
    if (this.disabled || (side === 'connection' && this.options.rightReadOnly)) return;
    if (!this.selected || this.selected.side === side) {
      this.selected = { side, id };
      this.highlight();
      return;
    }
    const pin = side === 'pin' ? id : this.selected.id;
    const connection = side === 'connection' ? id : this.selected.id;
    this.selected = null;
    this.changed(pin, connection);
  }
  private highlight() {
    for (const node of this.root.querySelectorAll<HTMLElement>('[data-map-side]')) {
      const active =
        node.dataset.mapSide === this.selected?.side && node.dataset.mapId === this.selected?.id;
      node.classList.toggle('selected', active);
      if (node.tagName === 'BUTTON') node.setAttribute('aria-pressed', String(active));
    }
  }
  bind(
    body: SymbolBody | null,
    endpoints: MappingEndpoint[],
    links: Map<string, string>,
    picture?: { data: string; mime: string } | null,
    options: MappingGraphOptions = {},
  ) {
    const active = document.activeElement;
    const focusedPort =
      active instanceof HTMLButtonElement && this.root.contains(active)
        ? active.matches('[data-map-id]')
          ? active
          : active.previousElementSibling
        : null;
    this.options = options;
    this.selected = null;
    this.links = links;
    this.symbol.replaceChildren(
      element('h3', '', options.leftTitle ?? body?.name ?? 'Choose a symbol'),
    );
    this.part.replaceChildren(element('h3', '', options.rightTitle ?? 'Manufacturer connections'));
    if (body && options.showPreviews !== false) {
      const preview = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
      preview.classList.add('part-mapping-preview');
      preview.setAttribute('aria-label', 'Symbol preview');
      paintSymbolPreview(preview, body);
      const group = preview.firstElementChild!;
      for (const pin of body.pins) {
        const hit = document.createElementNS(preview.namespaceURI, 'circle');
        hit.setAttribute('cx', String(Number(pin.position[0]) / 1000));
        hit.setAttribute('cy', String(Number(pin.position[1]) / 1000));
        hit.setAttribute('r', '2.5');
        hit.setAttribute('class', 'part-mapping-hit');
        hit.setAttribute('data-map-side', 'pin');
        const endpoint = options.previewEndpoints?.get(pin.id) ?? pin.id;
        hit.setAttribute('data-map-id', endpoint);
        hit.addEventListener('click', () => {
          if (!this.disabled) this.connect('pin', endpoint);
        });
        group.append(hit);
      }
      this.symbol.append(preview);
    } else if (options.left && options.showPreviews !== false) {
      this.symbol.append(element('div', 'part-mapping-placeholder', 'Device terminals'));
    }
    const left: MappingEndpoint[] =
      options.left ?? body?.pins.map((p) => ({ id: p.id, label: p.label })) ?? [];
    for (const endpoint of [...left].sort((a, b) =>
      a.label.localeCompare(b.label, undefined, { numeric: true }),
    )) {
      const row = element('div', 'part-mapping-port-row');
      const port = this.port('pin', endpoint.id, endpoint.label, endpoint.detail);
      const remove = element('button', '', '×');
      remove.type = 'button';
      remove.title = `${options.removeLabel ?? 'Remove mapping for pin'} ${endpoint.label}`;
      remove.setAttribute('aria-label', remove.title);
      remove.disabled = !links.has(endpoint.id) || this.disabled;
      remove.onclick = () => this.changed(endpoint.id, null);
      row.append(port, remove);
      this.symbol.append(row);
    }
    if (options.showPreviews !== false) {
      if (picture) {
        const img = element('img', 'part-mapping-preview');
        img.alt = 'Manufacturer part reference';
        img.src = `data:${picture.mime};base64,${picture.data}`;
        this.part.append(img);
      } else this.part.append(element('div', 'part-mapping-placeholder', 'Part connections'));
    }
    for (const endpoint of [...endpoints].sort((a, b) =>
      a.label.localeCompare(b.label, undefined, { numeric: true }),
    ))
      this.part.append(this.port('connection', endpoint.id, endpoint.label, endpoint.detail));
    if (focusedPort instanceof HTMLElement && focusedPort.dataset.mapId) {
      const port = Array.from(
        this.root.querySelectorAll<HTMLButtonElement>('button[data-map-id]'),
      ).find(
        (button) =>
          button.dataset.mapSide === focusedPort.dataset.mapSide &&
          button.dataset.mapId === focusedPort.dataset.mapId,
      );
      port?.focus({ preventScroll: true });
    }
    this.paint();
  }
  private port(side: string, id: string, label: string, detail?: string) {
    const button = element(
      'button',
      'part-mapping-port',
      `${label}${detail ? ` · ${detail}` : ''}`,
    );
    button.type = 'button';
    button.dataset.mapSide = side;
    button.dataset.mapId = id;
    button.setAttribute(
      'aria-label',
      `${side === 'pin' ? (this.options.leftLabel ?? 'Symbol pin') : (this.options.rightLabel ?? 'Part connection')} ${label}`,
    );
    if (detail) button.setAttribute('aria-description', detail);
    button.setAttribute('aria-pressed', 'false');
    button.disabled = this.disabled || (side === 'connection' && !!this.options.rightReadOnly);
    if (side === 'connection' && this.options.rightReadOnly)
      button.title = 'Informational reference; no checked physical contact is declared';
    button.onclick = () => {
      if (!this.disabled) this.connect(side, id);
    };
    return button;
  }
  /** Update an edited declaration caption without replacing focused endpoint controls. */
  heading(side: 'pin' | 'connection', text: string) {
    const heading = (side === 'pin' ? this.symbol : this.part).querySelector('h3');
    if (heading && heading.textContent !== text) {
      heading.textContent = text;
      this.paint();
    }
  }
  controls(disabled: boolean) {
    this.disabled = disabled;
    for (const button of this.root.querySelectorAll('button'))
      button.disabled =
        disabled ||
        (button.dataset.mapSide === 'connection' && !!this.options.rightReadOnly) ||
        (button.textContent === '×' &&
          !this.links.has(button.previousElementSibling?.getAttribute('data-map-id') ?? ''));
  }
  paint() {
    cancelAnimationFrame(this.frame);
    this.frame = requestAnimationFrame(() => {
      this.paths.replaceChildren();
      const bounds = this.root.getBoundingClientRect();
      this.paths.setAttribute('viewBox', `0 0 ${bounds.width} ${bounds.height}`);
      const ports = [...this.root.querySelectorAll<HTMLElement>('button[data-map-side]')];
      for (const [pin, connection] of this.links) {
        const a = ports
          .find((p) => p.dataset.mapSide === 'pin' && p.dataset.mapId === pin)
          ?.getBoundingClientRect();
        const b = ports
          .find((p) => p.dataset.mapSide === 'connection' && p.dataset.mapId === connection)
          ?.getBoundingClientRect();
        if (!a || !b) continue;
        const x1 = a.right - bounds.left,
          y1 = a.top + a.height / 2 - bounds.top;
        const x2 = b.left - bounds.left,
          y2 = b.top + b.height / 2 - bounds.top;
        const path = document.createElementNS(this.paths.namespaceURI, 'path');
        path.setAttribute(
          'd',
          `M ${x1} ${y1} C ${(x1 + x2) / 2} ${y1}, ${(x1 + x2) / 2} ${y2}, ${x2} ${y2}`,
        );
        this.paths.append(path);
      }
      this.highlight();
    });
  }
}
