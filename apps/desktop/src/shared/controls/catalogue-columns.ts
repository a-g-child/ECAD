/** Catalogue dividers trade width between neighbouring columns and preserve the table width. */
import { commandButton, element } from './ui';

export class CatalogueColumns {
  private widths: number[];
  private group = element('colgroup');
  private handles: HTMLElement[] = [];
  readonly reset = commandButton('Reset column widths', 'undo', '');
  constructor(
    private table: HTMLTableElement,
    private key: string,
    private defaults: number[],
    private minimums: number[],
    private storageOrder: number[] = defaults.map((_, i) => i),
  ) {
    this.widths = [...defaults];
    try {
      const saved = JSON.parse(localStorage.getItem(key) ?? 'null');
      if (
        Array.isArray(saved) &&
        saved.length === defaults.length &&
        storageOrder.every(
          (index, i) => Number.isInteger(saved[index]) && saved[index] >= minimums[i],
        ) &&
        saved.reduce((sum, n) => sum + n, 0) === this.total
      )
        this.widths = storageOrder.map((index) => saved[index]);
    } catch {
      /* Defaults also work when storage is unavailable. */
    }
    this.group.append(...defaults.map(() => element('col')));
    table.querySelector('colgroup')?.remove();
    table.prepend(this.group);
    this.render();
    this.reset.onclick = () => {
      this.widths = [...defaults];
      this.render();
      this.persist();
      this.handles[0]?.focus();
    };
  }
  private get total() {
    return this.defaults.reduce((sum, n) => sum + n, 0);
  }
  attach(cell: HTMLTableCellElement, index: number, label: string) {
    if (index === this.defaults.length - 1) return;
    const handle = element('span', 'column-divider');
    handle.tabIndex = 0;
    handle.title = `Resize ${label} column`;
    handle.setAttribute('role', 'separator');
    handle.setAttribute('aria-label', handle.title);
    handle.setAttribute('aria-orientation', 'vertical');
    cell.append(handle);
    this.handles.push(handle);
    const adjust = (value: number) => {
      const total = this.widths[index] + this.widths[index + 1];
      this.widths[index] = Math.max(
        this.minimums[index],
        Math.min(total - this.minimums[index + 1], value),
      );
      this.widths[index + 1] = total - this.widths[index];
      this.render();
    };
    let drag: { id: number; x: number; initial: number; pixels: number } | null = null;
    handle.onpointerdown = (event) => {
      if (event.button !== 0 || drag) return;
      handle.focus();
      handle.setPointerCapture(event.pointerId);
      drag = {
        id: event.pointerId,
        x: event.clientX,
        initial: this.widths[index],
        pixels: this.table.getBoundingClientRect().width,
      };
      event.preventDefault();
    };
    const move = (event: PointerEvent) => {
      if (drag && drag.id === event.pointerId)
        adjust(drag.initial + Math.round((this.total * (event.clientX - drag.x)) / drag.pixels));
    };
    handle.onpointermove = move;
    handle.onpointerup = (event) => {
      if (drag?.id !== event.pointerId) return;
      move(event);
      drag = null;
      this.persist();
    };
    handle.onlostpointercapture = () => {
      if (drag) adjust(drag.initial);
      drag = null;
    };
    handle.onkeydown = (event) => {
      if (drag || event.ctrlKey || event.metaKey || event.altKey || event.shiftKey) return;
      const steps: Record<string, number> = { ArrowLeft: -2, ArrowRight: 2, Home: -100, End: 100 };
      if (!Object.hasOwn(steps, event.key)) return;
      event.preventDefault();
      event.stopPropagation();
      adjust(this.widths[index] + steps[event.key]);
      this.persist();
    };
    this.render();
  }
  private render() {
    this.widths.forEach(
      (n, i) =>
        ((this.group.children[i] as HTMLTableColElement).style.width =
          (100 * n) / this.total + '%'),
    );
    this.handles.forEach((handle, i) => {
      handle.setAttribute('aria-valuemin', String(this.minimums[i]));
      handle.setAttribute(
        'aria-valuemax',
        String(this.widths[i] + this.widths[i + 1] - this.minimums[i + 1]),
      );
      handle.setAttribute('aria-valuenow', String(this.widths[i]));
      handle.setAttribute('aria-valuetext', Math.round((100 * this.widths[i]) / this.total) + '%');
    });
    this.reset.hidden = this.widths.every((width, i) => width === this.defaults[i]);
  }
  private persist() {
    try {
      const canonical: number[] = [];
      this.storageOrder.forEach((index, i) => (canonical[index] = this.widths[i]));
      localStorage.setItem(this.key, JSON.stringify(canonical));
    } catch {
      /* Keep session widths. */
    }
  }
}
