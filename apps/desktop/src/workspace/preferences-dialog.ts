/** Searchable workspace preferences compose existing owners outside document history. */
import { errorText } from '../bridge/transport';
import { element, icon } from '../shared/controls/ui';
import { appearancePreferences } from './appearance-preferences';
import type { WorkspacePanes } from './workspace-panes';
import type { PreferencePage } from './preference-page';
import { AppearancePage } from './appearance-page';
import { LayoutPage } from './layout-page';
import { UnitsPage } from './units-page';

const normalized = (text: string) => text.normalize('NFKD').replace(/\p{M}/gu, '').toLowerCase();
export class PreferencesDialog {
  private dialog = element('dialog', 'settings-dialog preferences-dialog');
  private search = element('input', 'preferences-search');
  private clear = element('button', 'plain', 'Clear search');
  private navigation = element('nav', 'preferences-navigation');
  private content = element('div', 'preferences-content');
  private empty = element(
    'p',
    'preferences-empty',
    'No matching preferences. Try theme, panes or units.',
  );
  private note = element('p', 'settings-note preferences-feedback');
  private error = element('p', 'settings-error preferences-error');
  private reset = element('button', 'plain');
  private appearance = new AppearancePage();
  private layout: LayoutPage;
  private units = new UnitsPage();
  private pages: PreferencePage[];
  private tabs = new Map<string, HTMLButtonElement>();
  private panels = new Map<string, HTMLElement>();
  private selected = 'appearance';
  private composing = false;
  private notice = '';
  get active() {
    return this.dialog.open;
  }

  constructor(
    private panes: WorkspacePanes,
    private changed: () => void,
    private status: (message: string) => void,
    private openDefaults: () => Promise<void>,
  ) {
    this.layout = new LayoutPage(panes);
    this.pages = [this.appearance, this.layout, this.units];
    this.dialog.setAttribute('aria-label', 'Preferences');
    this.dialog.dataset.focus = 'workspace';
    this.buildHeader();
    this.buildPages();
    this.buildFooter();
    this.dialog.addEventListener('cancel', (event) => {
      event.preventDefault();
      this.close();
    });
    this.dialog.addEventListener('compositionstart', () => {
      this.composing = true;
    });
    this.dialog.addEventListener('compositionend', () => {
      this.composing = false;
      this.render();
    });
    this.dialog.addEventListener('change', () => {
      this.notice = '';
      this.feedback();
    });
    this.dialog.addEventListener('keydown', (event) => {
      if (this.composing || event.isComposing) return;
      if ((event.ctrlKey || event.metaKey) && !event.altKey && event.key.toLowerCase() === 'f') {
        event.preventDefault();
        event.stopPropagation();
        this.search.focus();
        this.search.select();
      }
      if (
        event.repeat &&
        ['Enter', ' '].includes(event.key) &&
        event.target instanceof HTMLButtonElement
      )
        event.preventDefault();
    });
    document.body.append(this.dialog);
  }
  private buildHeader() {
    const header = element('header', 'settings-header');
    const heading = element('h2', '', 'Preferences');
    const searchBox = element('div', 'preferences-search-box');
    this.search.type = 'search';
    this.search.placeholder = 'Search preferences';
    this.search.setAttribute('aria-label', 'Search preferences');
    this.search.addEventListener('input', () => {
      if (!this.composing) this.render();
    });
    this.clear.type = 'button';
    this.clear.onclick = () => {
      this.search.value = '';
      this.render();
      this.search.focus();
    };
    searchBox.append(this.search, this.clear);
    header.append(heading, searchBox);
    this.dialog.append(header);
    this.search.addEventListener('keydown', (event) => {
      if (this.composing || event.isComposing || event.altKey || event.ctrlKey || event.metaKey)
        return;
      if (event.key === 'Escape' && this.search.value) {
        event.preventDefault();
        event.stopPropagation();
        this.search.value = '';
        this.render();
      } else if (event.key === 'ArrowDown') {
        event.preventDefault();
        this.visibleTabs()[0]?.focus();
      } else if (event.key === 'Enter') {
        event.preventDefault();
        event.stopPropagation();
        const panel = this.panels.get(this.selected);
        const match = panel?.querySelector<HTMLElement>('[data-search-match="true"] input');
        if (panel && !panel.hidden) (match ?? panel.querySelector<HTMLElement>('input'))?.focus();
      }
    });
  }
  private buildPages() {
    const body = element('div', 'preferences-body');
    this.navigation.setAttribute('role', 'tablist');
    this.navigation.setAttribute('aria-label', 'Preference categories');
    this.navigation.setAttribute('aria-orientation', 'vertical');
    for (const page of this.pages) {
      const tab = element('button', 'preferences-category');
      tab.type = 'button';
      tab.id = `preference-category-${page.id}`;
      tab.setAttribute('role', 'tab');
      tab.setAttribute('aria-controls', `preference-page-${page.id}`);
      tab.append(icon(page.icon), element('span', '', page.label));
      tab.onclick = () => {
        this.selected = page.id;
        this.render();
      };
      this.tabs.set(page.id, tab);
      this.navigation.append(tab);
      const panel = element('section', 'preferences-page');
      panel.id = `preference-page-${page.id}`;
      panel.setAttribute('role', 'tabpanel');
      panel.setAttribute('aria-labelledby', tab.id);
      panel.append(
        element('h3', '', page.label),
        element('p', 'settings-note', page.description),
        page.root,
      );
      this.panels.set(page.id, panel);
      this.content.append(panel);
    }
    this.empty.setAttribute('role', 'status');
    this.content.append(this.empty);
    body.append(this.navigation, this.content);
    this.dialog.append(body);
    this.navigation.addEventListener('keydown', (event) => {
      if (
        this.composing ||
        event.isComposing ||
        event.altKey ||
        event.ctrlKey ||
        event.metaKey ||
        event.shiftKey
      )
        return;
      const rows = this.visibleTabs();
      const at = rows.indexOf(event.target as HTMLButtonElement);
      if (at < 0 || !['ArrowDown', 'ArrowUp', 'Home', 'End'].includes(event.key)) return;
      event.preventDefault();
      event.stopPropagation();
      const index =
        event.key === 'Home'
          ? 0
          : event.key === 'End'
            ? rows.length - 1
            : (at + (event.key === 'ArrowDown' ? 1 : -1) + rows.length) % rows.length;
      rows[index].click();
      rows[index].focus();
    });
  }
  private buildFooter() {
    this.note.setAttribute('role', 'status');
    this.error.setAttribute('role', 'alert');
    this.reset.onclick = () => {
      this.current().reset();
      this.notice = '';
      this.feedback();
    };
    const cancel = element('button', 'plain', 'Cancel');
    cancel.onclick = () => this.close();
    const apply = element('button', 'plain', 'Apply');
    apply.onclick = () => this.commit();
    const okay = element('button', 'primary', 'OK');
    okay.onclick = () => {
      if (this.commit()) this.close();
    };
    const footer = element('footer', 'settings-footer');
    const defaults = element('button', 'plain', 'Object defaults…');
    defaults.type = 'button';
    defaults.onclick = async () => {
      defaults.disabled = true;
      try {
        await this.openDefaults();
      } catch (error) {
        this.error.textContent = errorText(error);
        this.feedback();
      } finally {
        defaults.disabled = false;
      }
    };
    footer.append(defaults, this.reset, cancel, apply, okay);
    this.dialog.append(this.error, this.note, footer);
  }
  open() {
    if (this.active) return;
    for (const page of this.pages) page.load();
    this.panes.previewPreference(this.panes.preferenceValue);
    this.selected = 'appearance';
    this.search.value = '';
    this.notice = '';
    this.error.textContent = '';
    this.render();
    this.dialog.showModal();
    this.changed();
    this.search.focus();
  }
  private current() {
    return this.pages.find((p) => p.id === this.selected)!;
  }
  private visibleTabs() {
    return [...this.tabs.values()].filter((tab) => !tab.hidden);
  }
  private render() {
    const terms = normalized(this.search.value).trim().split(/\s+/).filter(Boolean);
    const matches = this.pages.filter((page) => {
      const fields = [...page.root.querySelectorAll<HTMLElement>('[data-preference-keywords]')];
      const text = normalized(
        `${page.label} ${page.description} ${page.keywords} ${fields.map((f) => f.dataset.preferenceKeywords).join(' ')}`,
      );
      for (const field of fields)
        field.dataset.searchMatch = String(
          !!terms.length &&
            terms.every((term) => normalized(field.dataset.preferenceKeywords!).includes(term)),
        );
      return terms.every((term) => text.includes(term));
    });
    if (matches.length && !matches.some((p) => p.id === this.selected))
      this.selected = matches[0].id;
    for (const page of this.pages) {
      const tab = this.tabs.get(page.id)!;
      const visible = matches.includes(page);
      const active = visible && page.id === this.selected;
      tab.hidden = !visible;
      tab.tabIndex = active ? 0 : -1;
      tab.setAttribute('aria-selected', String(active));
      this.panels.get(page.id)!.hidden = !active;
    }
    this.empty.hidden = !!matches.length;
    this.clear.hidden = !this.search.value;
    this.reset.disabled = !matches.length;
    this.feedback();
  }
  private feedback() {
    this.reset.textContent = `Reset ${this.current().label.toLowerCase()}`;
    this.note.textContent = this.notice || this.current().issue;
    this.note.hidden = !this.note.textContent;
    this.error.hidden = !this.error.textContent;
  }
  private commit() {
    try {
      // Unit validation must succeed before any other owner advances its baseline.
      this.units.apply();
      this.appearance.apply();
      this.layout.apply();
      appearancePreferences.cancel();
      this.panes.cancelPreference();
      for (const page of this.pages) page.load();
      this.panes.previewPreference(this.panes.preferenceValue);
      this.notice = this.pages
        .map((p) => p.issue)
        .filter(Boolean)
        .join(' ');
      this.error.textContent = '';
      this.feedback();
      this.status(this.notice || 'Preferences saved · drawing content unchanged');
      return true;
    } catch (error) {
      this.error.textContent = (error as Error).message;
      this.feedback();
      return false;
    }
  }
  private close() {
    appearancePreferences.cancel();
    this.panes.cancelPreference();
    this.dialog.close();
    this.changed();
  }
}
