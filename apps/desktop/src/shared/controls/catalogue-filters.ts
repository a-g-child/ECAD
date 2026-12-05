/** Independent column predicates and removable active filters shared by every catalogue. */
import { commandButton, element } from './ui';
type Header = {
  root: HTMLSpanElement;
  input: HTMLInputElement;
  clear: HTMLButtonElement;
  button: HTMLButtonElement;
};
export class CatalogueFilters {
  readonly root = element('div', 'catalogue-filter-bar');
  private values = new Map<string, string>();
  private headers = new Map<string, Header>();
  private composing = false;
  constructor(private changed: () => void) {
    this.root.setAttribute('role', 'group');
    this.root.setAttribute('aria-label', 'Column filters');
    this.root.hidden = true;
  }
  matches(value: (key: string) => string) {
    for (const [key, query] of this.values)
      if (!value(key).toLocaleLowerCase().includes(query.trim().toLocaleLowerCase())) return false;
    return true;
  }
  forget(key: string) {
    this.values.delete(key);
    this.sync();
  }
  retain(keys: string[]) {
    for (const key of this.values.keys()) if (!keys.includes(key)) this.values.delete(key);
    this.sync();
  }
  resetHeaders() {
    this.headers.clear();
  }
  controls(composing: boolean) {
    this.composing = composing;
    for (const h of this.headers.values()) h.clear.disabled = composing;
    for (const b of this.root.querySelectorAll('button')) b.disabled = composing;
  }
  header(key: string, button: HTMLButtonElement) {
    const root = element('span', 'catalogue-column-filter-control');
    const input = element('input', 'catalogue-column-filter');
    const clear = commandButton(`Clear ${key} filter`, 'close', '');
    clear.classList.add('catalogue-filter-clear');
    input.type = 'search';
    input.placeholder = 'Filter ' + key;
    input.setAttribute('aria-label', 'Filter ' + key);
    input.value = this.values.get(key) ?? '';
    input.hidden = root.hidden = !input.value;
    clear.hidden = !input.value;
    clear.disabled = this.composing;
    input.oninput = () => this.set(key, input.value);
    input.onblur = () => {
      input.hidden = root.hidden = !this.values.has(key);
    };
    input.onkeydown = (e) => {
      if (e.key === 'Escape' && !e.isComposing) {
        e.preventDefault();
        e.stopPropagation();
        this.set(key, '');
        button.focus();
      }
    };
    input.addEventListener('compositionstart', () => this.controls(true));
    input.addEventListener('compositionend', () => this.controls(false));
    clear.onclick = () => {
      this.set(key, '');
      button.focus();
    };
    root.append(input, clear);
    this.headers.set(key, { root, input, clear, button });
    return {
      root,
      open: (seed?: string) => {
        root.hidden = input.hidden = false;
        input.focus();
        if (seed !== undefined) {
          input.value = seed;
          this.set(key, seed);
        } else input.select();
      },
    };
  }
  private set(key: string, value: string) {
    if (value.trim()) this.values.set(key, value);
    else this.values.delete(key);
    this.sync();
    this.changed();
  }
  private sync() {
    for (const [key, h] of this.headers) {
      const value = this.values.get(key) ?? '';
      if (h.input.value !== value) h.input.value = value;
      h.clear.hidden = !value;
      if (document.activeElement !== h.input) h.root.hidden = h.input.hidden = !value;
    }
    this.root.replaceChildren();
    for (const [key, value] of this.values) {
      const chip = element('span', 'catalogue-filter-chip');
      const clear = commandButton(`Remove ${key} filter`, 'close', '');
      clear.disabled = this.composing;
      clear.onclick = () => {
        this.set(key, '');
        const header = this.headers.get(key)?.button;
        if (header?.isConnected) header.focus();
        else this.root.parentElement?.querySelector<HTMLInputElement>('.library-search')?.focus();
      };
      chip.append(element('span', '', `${key}: ${value}`), clear);
      this.root.append(chip);
    }
    this.root.hidden = !this.values.size;
  }
}
