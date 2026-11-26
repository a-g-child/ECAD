/** Editor-neutral tab presentation. Owners supply identity, labels, state and registered actions. */
import { element, icon } from '../shared/controls/ui';
export interface EditorTab {
  key: string;
  kind: 'sheet' | 'template' | 'symbol';
  label: string;
  description: string;
  panel: string;
  dirty: boolean;
}
export class EditorTabs {
  private rows: EditorTab[] = [];
  private active = '';
  private list = element('div', 'editor-tab-list');
  private overflow = element('select', 'editor-overflow');
  private locked = false;
  private dragging = '';
  private pendingFocus: 'active' | 'list' | null = null;
  constructor(
    root: HTMLElement,
    private action: (id: string, key?: string, before?: string) => void,
  ) {
    root.dataset.focus = 'workspace';
    new ResizeObserver(() => this.revealActive()).observe(this.list);
    this.list.setAttribute('role', 'tablist');
    this.list.setAttribute('aria-label', 'Open visual editors');
    this.overflow.setAttribute('aria-label', 'Open editors');
    this.overflow.addEventListener('change', () => {
      const key = this.overflow.value;
      this.overflow.value = '';
      this.action('workspace.editor.activate', key);
    });
    // Keep contextual text focused until its explicit activation guard has completed it.
    this.list.addEventListener('pointerdown', (event) => {
      if (
        event.button === 0 &&
        (document.activeElement?.matches('input,textarea,[contenteditable="true"]') ?? false)
      )
        event.preventDefault();
    });
    root.append(this.list, this.overflow);
  }
  get keys() {
    return this.rows.map((row) => row.key);
  }
  update(rows: EditorTab[], active: string) {
    const previous = this.active;
    const signature = JSON.stringify([this.rows, this.active]);
    const byKey = new Map(rows.map((row) => [row.key, row]));
    const order = [...this.keys.filter((key) => byKey.has(key))];
    for (const row of rows) if (!order.includes(row.key)) order.push(row.key);
    this.rows = order.map((key) => byKey.get(key)!);
    this.active = active;
    if (signature === JSON.stringify([this.rows, this.active])) return;
    this.render();
    if (previous !== active) this.revealActive();
  }
  reorder(key: string, before: string) {
    const row = this.rows.find((row) => row.key === key);
    if (!row || key === before || !this.keys.includes(before)) return;
    this.rows = this.rows.filter((row) => row.key !== key);
    this.rows.splice(
      this.rows.findIndex((row) => row.key === before),
      0,
      row,
    );
    this.render();
  }
  move(key: string, offset: number) {
    const from = this.keys.indexOf(key);
    const to = from + offset;
    if (from < 0 || to < 0 || to >= this.rows.length) return;
    const [row] = this.rows.splice(from, 1);
    this.rows.splice(to, 0, row);
    this.render();
  }
  setLocked(locked: boolean) {
    this.locked = locked;
    for (const button of this.list.querySelectorAll<HTMLButtonElement>('button'))
      button.disabled = locked;
    this.overflow.disabled = locked || !this.rows.length;
    if (!locked && this.pendingFocus) {
      const focus = this.pendingFocus;
      this.pendingFocus = null;
      if (focus === 'list') this.focusList();
      else this.focusActive();
    }
  }
  focusList() {
    if (this.locked) {
      this.pendingFocus = 'list';
      return;
    }
    this.overflow.focus();
  }
  focusActive() {
    if (this.locked) {
      this.pendingFocus = 'active';
      return;
    }
    this.revealActive();
    this.list.querySelector<HTMLButtonElement>('[aria-selected="true"]')?.focus();
  }
  private revealActive() {
    Array.from(this.list.children)
      .find((node) => (node as HTMLElement).dataset.key === this.active)
      ?.scrollIntoView({ block: 'nearest', inline: 'nearest' });
  }
  private render() {
    const focused = document.activeElement as HTMLElement | null;
    const focusKey = this.list.contains(focused) ? focused?.dataset.editorKey : null;
    const focusClose = focused?.classList.contains('editor-tab-close');
    const scroll = this.list.scrollLeft;
    this.list.replaceChildren(
      ...this.rows.map((row, index) => {
        const item = element('div', 'editor-tab');
        const tab = element('button', 'editor-tab-label', `${row.label}${row.dirty ? ' •' : ''}`);
        item.dataset.key = row.key;
        item.dataset.kind = row.kind;
        const glyph = icon(
          row.kind === 'template' ? 'table' : row.kind === 'symbol' ? 'symbols' : 'sheet',
        );
        glyph.classList.add('editor-tab-icon');
        tab.replaceChildren(glyph, element('span', 'editor-tab-title', tab.textContent ?? ''));
        item.classList.toggle('active', row.key === this.active);
        item.draggable = true;
        tab.type = 'button';
        tab.dataset.editorKey = row.key;
        tab.setAttribute('role', 'tab');
        tab.setAttribute('aria-selected', String(row.key === this.active));
        tab.setAttribute('aria-controls', row.panel);
        tab.title = row.description;
        tab.setAttribute('aria-label', `${row.label}${row.dirty ? ' · unsaved changes' : ''}`);
        tab.tabIndex = row.key === this.active || (!this.active && index === 0) ? 0 : -1;
        tab.addEventListener('click', () => this.action('workspace.editor.activate', row.key));
        tab.addEventListener('keydown', (event) => {
          if (!['ArrowLeft', 'ArrowRight', 'Home', 'End'].includes(event.key)) return;
          event.preventDefault();
          event.stopPropagation();
          const next =
            event.key === 'Home'
              ? 0
              : event.key === 'End'
                ? this.rows.length - 1
                : (index + (event.key === 'ArrowLeft' ? -1 : 1) + this.rows.length) %
                  this.rows.length;
          const tabs = this.list.querySelectorAll<HTMLButtonElement>('[role="tab"]');
          for (const button of tabs) button.tabIndex = -1;
          tabs[next]?.focus();
          if (tabs[next]) tabs[next].tabIndex = 0;
        });
        const close = element('button', 'editor-tab-close');
        close.append(icon('close'));
        close.type = 'button';
        close.dataset.editorKey = row.key;
        close.setAttribute('aria-label', `Close ${row.label}`);
        close.addEventListener('click', () => this.action('workspace.editor.close', row.key));
        item.addEventListener('dragstart', (event) => {
          if (this.locked) {
            event.preventDefault();
            return;
          }
          this.dragging = row.key;
          event.dataTransfer?.setData('text/plain', row.key);
        });
        item.addEventListener('dragover', (event) => {
          if (!this.locked && this.dragging) event.preventDefault();
        });
        item.addEventListener('drop', (event) => {
          event.preventDefault();
          if (!this.locked && this.dragging)
            this.action('workspace.editor.reorder', this.dragging, row.key);
          this.dragging = '';
        });
        item.addEventListener('dragend', () => {
          this.dragging = '';
        });
        item.append(tab, close);
        return item;
      }),
    );
    const prompt = element('option', '', '≡');
    prompt.value = '';
    prompt.disabled = true;
    this.overflow.title = `Open editors (${this.rows.length})`;
    this.overflow.replaceChildren(
      prompt,
      ...this.rows.map((row) => {
        const option = element('option', '', `${row.label}${row.dirty ? ' •' : ''}`);
        option.value = row.key;
        return option;
      }),
    );
    this.overflow.value = '';
    this.list.scrollLeft = scroll;
    this.setLocked(this.locked);
    if (focusKey) {
      const item = Array.from(this.list.querySelectorAll<HTMLButtonElement>('button')).find(
        (button) =>
          button.dataset.editorKey === focusKey &&
          button.classList.contains('editor-tab-close') === focusClose,
      );
      item?.focus();
    }
  }
}
