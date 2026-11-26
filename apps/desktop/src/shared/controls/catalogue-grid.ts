/** Shared catalogue header interactions. Presentation preferences never edit library data. */
import { CatalogueColumns } from './catalogue-columns';
import { commandButton, element } from './ui';
export class CatalogueGrid {
  readonly tools = element('span');
  private readonly filters = new Map<string, string>();
  private visibility = commandButton('Choose visible columns', 'eye', '');
  private menu = element('div', 'catalogue-column-menu');
  private choices: string[];
  private order: string[];
  private head: HTMLTableRowElement;
  private dragged = '';
  private activeCell?: { rowId: string; column: string };
  sort: string;
  descending = false;
  constructor(
    private table: HTMLTableElement,
    private key: string,
    private defaults: string[],
    extras: string[],
    private weights: number[],
    private mins: number[],
    private changed: () => void,
  ) {
    this.sort = defaults[0];
    this.choices = [...defaults, ...extras];
    this.order = [...defaults];
    try {
      const saved: unknown = JSON.parse(localStorage.getItem(key + '.visible') ?? 'null');
      if (
        Array.isArray(saved) &&
        saved.includes(defaults[0]) &&
        saved.every((k) => typeof k === 'string')
      )
        this.order = [...new Set<string>(saved)];
    } catch {
      /* Session preferences remain usable. */
    }
    this.visibility.setAttribute('aria-expanded', 'false');
    this.visibility.onclick = () => {
      if (this.menu.matches(':popover-open')) this.menu.hidePopover();
      else {
        const rect = this.visibility.getBoundingClientRect();
        this.context(null, rect.left, rect.bottom);
      }
    };
    this.menu.popover = 'manual';
    const dismissOutside = (event: Event) => {
      if (
        event.target instanceof Node &&
        !this.menu.contains(event.target) &&
        !this.visibility.contains(event.target)
      )
        this.menu.hidePopover();
    };
    this.menu.addEventListener('toggle', () => {
      this.visibility.setAttribute('aria-expanded', String(this.menu.matches(':popover-open')));
      if (this.menu.matches(':popover-open')) {
        document.addEventListener('pointerdown', dismissOutside, true);
        document.addEventListener('focusin', dismissOutside, true);
      } else {
        document.removeEventListener('pointerdown', dismissOutside, true);
        document.removeEventListener('focusin', dismissOutside, true);
      }
    });
    this.menu.setAttribute('role', 'group');
    this.menu.setAttribute('aria-label', 'Visible columns');
    this.head = table.createTHead().insertRow();
    this.build();
  }
  get visible() {
    return this.order.filter((k) => this.choices.includes(k));
  }
  bindResult(row: HTMLTableRowElement, rowId: string, select: () => boolean) {
    row.onclick = (event) => {
      const cell = event.target instanceof Element ? event.target.closest('td') : null;
      if (!cell || cell.parentElement !== row) return;
      const previous = this.activeCell;
      this.activeCell = { rowId, column: this.visible[cell.cellIndex] };
      if (!select()) this.activeCell = previous;
    };
  }
  markResult(row: HTMLTableRowElement, rowId: string, selected: boolean) {
    const columns = this.visible;
    const active = this.activeCell?.rowId === rowId ? this.activeCell.column : undefined;
    const column = active && columns.includes(active) ? active : this.defaults[0];
    for (const cell of row.cells)
      cell.classList.toggle('selected', selected && columns[cell.cellIndex] === column);
    row.querySelector('button')?.setAttribute('aria-pressed', String(selected));
  }
  setChoices(choices: string[]) {
    if (JSON.stringify(choices) === JSON.stringify(this.choices)) return;
    this.choices = choices;
    if (!choices.includes(this.sort)) {
      this.sort = this.defaults[0];
      this.descending = false;
    }
    for (const key of this.filters.keys()) if (!choices.includes(key)) this.filters.delete(key);
    this.build();
  }
  matches(value: (key: string) => string) {
    for (const [key, query] of this.filters)
      if (!value(key).toLocaleLowerCase().includes(query.trim().toLocaleLowerCase())) return false;
    return true;
  }
  private update() {
    try {
      localStorage.setItem(this.key + '.visible', JSON.stringify(this.order));
    } catch {
      /* Session only. */
    }
    this.build();
    this.changed();
  }
  private move(key: string, to: string) {
    const order = this.visible;
    const index = order.indexOf(to);
    if (index < 0 || !order.includes(key) || key === to) return;
    order.splice(order.indexOf(key), 1);
    order.splice(index, 0, key);
    this.order = order;
    this.update();
  }
  private context(key: string | null, x: number, y: number) {
    this.menu.replaceChildren();
    this.menu.onkeydown = (event) => {
      if (event.key === 'Escape') {
        event.preventDefault();
        event.stopPropagation();
        this.menu.hidePopover();
        if (key === null) this.visibility.focus();
        else this.focusHeader(key);
      }
    };
    const order = this.visible;
    for (const [label, offset] of [
      ['Move column left', -1],
      ['Move column right', 1],
    ] as const) {
      if (key === null) break;
      const target = order[order.indexOf(key) + offset];
      const button = element('button', 'plain', label);
      button.disabled = !target;
      button.onclick = () => {
        this.menu.hidePopover();
        this.move(key, target);
        this.focusHeader(key);
      };
      this.menu.append(button);
    }
    for (const name of this.choices) {
      const label = element('label'),
        box = element('input');
      box.type = 'checkbox';
      box.checked = order.includes(name);
      box.disabled = name === this.defaults[0];
      box.onchange = () => {
        this.menu.hidePopover();
        if (box.checked) this.order.push(name);
        else {
          this.order = this.order.filter((k) => k !== name);
          this.filters.delete(name);
          if (this.sort === name) {
            this.sort = this.defaults[0];
            this.descending = false;
          }
        }
        this.update();
        if (key === null) this.visibility.focus();
        else this.focusHeader(this.visible.includes(key) ? key : this.defaults[0]);
      };
      label.append(box, document.createTextNode(name));
      this.menu.append(label);
    }
    this.menu.showPopover();
    this.menu.style.left = Math.max(0, Math.min(x, innerWidth - this.menu.offsetWidth)) + 'px';
    this.menu.style.top = Math.max(0, Math.min(y, innerHeight - this.menu.offsetHeight)) + 'px';
    this.menu.querySelector<HTMLElement>('button:enabled,input:enabled')?.focus();
  }
  private focusHeader(key: string) {
    this.head.cells[this.visible.indexOf(key)]?.querySelector('button')?.focus();
  }
  private build() {
    this.menu.replaceChildren();
    this.head.replaceChildren();
    const order = this.visible;
    const canonical = this.choices.filter((k) => order.includes(k));
    const standard = JSON.stringify(canonical) === JSON.stringify(this.defaults);
    const layout = new CatalogueColumns(
      this.table,
      standard ? this.key : this.key + '.' + JSON.stringify(canonical),
      order.map((k) => this.weights[this.defaults.indexOf(k)] ?? 20),
      order.map((k) => this.mins[this.defaults.indexOf(k)] ?? 10),
      order.map((k) => canonical.indexOf(k)),
    );
    this.tools.replaceChildren(this.visibility, layout.reset, this.menu);
    this.table.style.minWidth = Math.max(440, order.length * 80) + 'px';
    for (const key of order) {
      const cell = element('th'),
        button = element('button', 'plain', key),
        input = element('input', 'catalogue-column-filter');
      cell.scope = 'col';
      button.type = 'button';
      button.dataset.sortColumn = key;
      input.type = 'search';
      input.placeholder = 'Filter ' + key;
      input.setAttribute('aria-label', 'Filter ' + key);
      input.value = this.filters.get(key) ?? '';
      input.hidden = !input.value;
      button.title = `${key} — click to sort and type to filter. Drag to reorder or right-click to choose columns.`;
      button.onclick = (e) => {
        this.descending = this.sort === key && !this.descending;
        this.sort = key;
        this.changed();
        if (e.detail) {
          input.hidden = false;
          input.focus();
          input.select();
        } else button.focus();
      };
      button.onkeydown = (e) => {
        if (e.key === 'ContextMenu' || (e.shiftKey && e.key === 'F10')) {
          e.preventDefault();
          const rect = cell.getBoundingClientRect();
          this.context(key, rect.left, rect.bottom);
          return;
        }
        if (
          e.key.length === 1 &&
          e.key !== ' ' &&
          !e.ctrlKey &&
          !e.metaKey &&
          !e.altKey &&
          !e.isComposing
        ) {
          e.preventDefault();
          input.hidden = false;
          input.focus();
          input.value = e.key;
          input.dispatchEvent(new Event('input'));
        }
      };
      input.oninput = () => {
        if (input.value) this.filters.set(key, input.value);
        else this.filters.delete(key);
        this.changed();
      };
      input.onblur = () => {
        input.hidden = !input.value;
      };
      input.onkeydown = (e) => {
        if (e.key === 'Escape' && !e.isComposing) {
          e.preventDefault();
          e.stopPropagation();
          input.value = '';
          input.dispatchEvent(new Event('input'));
          button.focus();
        }
      };
      cell.oncontextmenu = (e) => {
        e.preventDefault();
        this.context(key, e.clientX, e.clientY);
      };
      button.draggable = true;
      button.ondragstart = (e) => {
        this.dragged = key;
        e.dataTransfer?.setData('text/plain', key);
        if (e.dataTransfer) e.dataTransfer.effectAllowed = 'move';
      };
      button.ondragend = () => {
        this.dragged = '';
      };
      cell.ondragover = (e) => {
        if (this.dragged) e.preventDefault();
      };
      cell.ondrop = (e) => {
        if (this.dragged) {
          e.preventDefault();
          const from = this.dragged;
          this.dragged = '';
          this.move(from, key);
        }
      };
      cell.append(button, input);
      this.head.append(cell);
      layout.attach(cell, cell.cellIndex, key);
    }
    this.markSort();
  }
  markSort() {
    const visible = this.visible;
    for (const cell of this.head.cells) {
      if (visible[cell.cellIndex] === this.sort)
        cell.setAttribute('aria-sort', this.descending ? 'descending' : 'ascending');
      else cell.removeAttribute('aria-sort');
    }
  }
}
