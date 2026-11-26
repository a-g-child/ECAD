/** Edits tag membership locally and suggests spellings already used in this library. */
import { element } from './ui';
import './catalogue-tags.css';

const tagKey = (tag: string) => tag.trim().toLowerCase();

export class CatalogueTags {
  readonly root = element('div', 'settings-field catalogue-tags');
  private pills = element('div', 'catalogue-tag-pills');
  private input = element('input', 'property-input');
  private list = element('div', 'catalogue-tag-options');
  private tags: string[] = [];
  private catalogue = new Map<string, string>();
  private active = -1;

  constructor(
    private changed: () => void,
    name = 'Tags',
    private commaSeparated = false,
  ) {
    const label = element('label', '', name);
    this.input.id = label.htmlFor = 'catalogue-tag-' + crypto.randomUUID();
    this.input.placeholder = 'Add a tag, then press Enter';
    this.input.setAttribute('role', 'combobox');
    this.input.setAttribute('aria-autocomplete', 'list');
    this.input.autocomplete = 'off';
    this.list.id = this.input.id + '-suggestions';
    this.list.setAttribute('role', 'listbox');
    this.list.setAttribute('aria-label', 'Suggested tags');
    this.input.setAttribute('aria-controls', this.list.id);
    this.close();
    const editor = element('div', 'catalogue-tag-editor');
    editor.append(this.pills, this.input, this.list);
    this.root.append(label, editor);
    this.input.addEventListener('input', () => {
      this.suggest();
      changed();
    });
    this.input.addEventListener('focus', () => this.suggest());
    this.input.addEventListener('blur', () => this.close());
    this.input.addEventListener('keydown', (event) => {
      if (
        event.isComposing ||
        event.keyCode === 229 ||
        event.ctrlKey ||
        event.metaKey ||
        event.altKey
      )
        return;
      if (event.key === 'Enter') {
        event.preventDefault();
        event.stopPropagation();
        this.commit(this.list.children[this.active]?.textContent ?? this.input.value);
      } else if (!this.list.hidden) {
        if (event.key === 'Escape') this.close();
        else if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
          const count = this.list.children.length;
          const step = event.key === 'ArrowDown' ? 1 : -1;
          this.active =
            this.active < 0 ? (step > 0 ? 0 : count - 1) : (this.active + count + step) % count;
          Array.from(this.list.children).forEach((option, i) =>
            option.setAttribute('aria-selected', String(i === this.active)),
          );
          const option = this.list.children[this.active];
          this.input.setAttribute('aria-activedescendant', option.id);
          option.scrollIntoView({ block: 'nearest' });
        } else return;
        event.preventDefault();
        event.stopPropagation();
      }
    });
  }
  bind(revisions: ReadonlyArray<{ removed: boolean; tags: string[] }>, tags: string[]) {
    this.catalogue.clear();
    for (const row of revisions) {
      if (row.removed) continue;
      for (const tag of row.tags) {
        const key = tagKey(tag);
        if (!this.catalogue.has(key)) this.catalogue.set(key, tag.trim());
      }
    }
    this.tags = [...tags];
    this.input.value = '';
    this.close();
    this.renderPills();
  }
  /** Explicit Save also accepts the final typed tag. */
  value(text = this.input.value) {
    const values = [...this.tags];
    for (const raw of this.commaSeparated ? text.split(',') : [text]) {
      const key = tagKey(raw);
      if (key && !values.some((tag) => tagKey(tag) === key))
        values.push(this.catalogue.get(key) ?? raw.trim());
    }
    return values;
  }
  set disabled(disabled: boolean) {
    this.input.disabled = disabled;
    this.pills.querySelectorAll('button').forEach((b) => (b.disabled = disabled));
    if (disabled) this.close();
  }
  private commit(tag: string) {
    if (!tag.trim()) return;
    this.tags = this.value(tag);
    this.input.value = '';
    this.close();
    this.renderPills();
    this.changed();
  }
  private renderPills() {
    this.pills.replaceChildren();
    for (const tag of this.tags) {
      const pill = element('span', 'catalogue-tag-pill');
      const remove = element('button', 'plain', '×');
      remove.type = 'button';
      remove.setAttribute('aria-label', 'Remove tag ' + tag);
      remove.addEventListener('click', () => {
        this.tags = this.tags.filter((t) => t !== tag);
        this.renderPills();
        this.input.focus();
        this.suggest();
        this.changed();
      });
      pill.append(element('span', '', tag), remove);
      this.pills.append(pill);
    }
  }
  private close() {
    this.active = -1;
    this.list.replaceChildren();
    this.list.hidden = true;
    this.input.setAttribute('aria-expanded', 'false');
    this.input.removeAttribute('aria-activedescendant');
  }
  private suggest() {
    this.close();
    const query = tagKey(this.input.value);
    if (!query) return;
    const selected = new Set(this.tags.map(tagKey));
    const matches = [...this.catalogue.entries()]
      .filter(([key]) => key.includes(query) && !selected.has(key))
      .sort(
        ([a], [b]) =>
          Number(b.startsWith(query)) - Number(a.startsWith(query)) || a.localeCompare(b),
      );
    for (const [, tag] of matches.slice(0, 10)) {
      const option = element('div', 'catalogue-tag-option', tag);
      option.id = this.list.id + '-' + this.list.childElementCount;
      option.setAttribute('role', 'option');
      option.setAttribute('aria-selected', 'false');
      option.addEventListener('mousedown', (e) => e.preventDefault());
      option.addEventListener('click', () => this.commit(tag));
      this.list.append(option);
    }
    this.list.hidden = !this.list.childElementCount;
    this.input.setAttribute('aria-expanded', String(!this.list.hidden));
  }
}
