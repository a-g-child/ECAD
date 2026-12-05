/** Selection-only MFP library: shared facets, columns, filters and thumbnail views. */
import { element } from '../shared/controls/ui';
import { dialogFrame } from '../shared/controls/dialog-frame';
import { ManufacturerResults } from './manufacturer-library-results';
import {
  ManufacturerLibraryTree,
  manufacturerInScope,
  type ManufacturerScope,
} from './manufacturer-library-tree';
import type { ManufacturerLibraryData } from '../bridge/manufacturer-library-types';
import type { ManufacturerPart } from '../bridge/manufacturer-part-types';
export class ManufacturerPartPickerDialog {
  private dialog = element('dialog', 'settings-dialog mfp-library-picker');
  private search = element('input', 'library-search');
  private scope: ManufacturerScope = { source: 'all' };
  private tree = new ManufacturerLibraryTree((scope) => {
    this.scope = scope;
    this.render();
  });
  private results = new ManufacturerResults(this.search, (part) => {
    this.selected = part.key;
    this.results.highlight(part.key);
    this.controls();
    return true;
  });
  private select = element('button', '', 'Select MFP');
  private close = element('button', '', 'Cancel');
  private label = element('p', 'settings-note');
  private data: ManufacturerLibraryData | null = null;
  private selected = '';
  private composing = false;
  private resolve: ((key: string | null) => void) | null = null;
  private focus: HTMLElement | null = null;
  constructor() {
    this.dialog.setAttribute('aria-label', 'Choose manufacturer part');
    this.search.type = 'search';
    this.search.placeholder = 'Search manufacturer parts';
    this.search.setAttribute('aria-label', 'Search manufacturer parts');
    this.search.oninput = () => this.render();
    this.select.type = this.close.type = 'button';
    this.select.onclick = () => {
      if (!this.select.disabled) this.finish(this.selected);
    };
    this.close.onclick = () => this.cancel();
    this.dialog.addEventListener('cancel', (event) => {
      event.preventDefault();
      if (!this.composing) this.cancel();
    });
    this.dialog.addEventListener('close', () => {
      if (!this.dialog.open) this.finish(null);
    });
    this.dialog.addEventListener('keydown', (event) => {
      event.stopPropagation();
      if (event.isComposing || this.composing || event.repeat) {
        if (['Enter', ' '].includes(event.key) && event.target instanceof HTMLButtonElement)
          event.preventDefault();
        return;
      }
      if (event.key === 'Enter' && (event.ctrlKey || event.metaKey)) {
        event.preventDefault();
        this.select.click();
      }
    });
    this.dialog.addEventListener('compositionstart', () => {
      this.composing = true;
      this.controls();
    });
    this.dialog.addEventListener('compositionend', () => {
      this.composing = false;
      this.render();
    });
    const content = element('div', 'mfp-picker-content');
    content.append(this.tree.root, this.results.root);
    const actions = element('div', 'settings-actions');
    actions.append(this.label, this.close, this.select);
    this.dialog.append(element('h2', '', 'Choose manufacturer part'), content, actions);
    dialogFrame(this.dialog, 'parts', this.select, this.close);
    document.body.append(this.dialog);
  }
  choose(data: ManufacturerLibraryData, selected: string): Promise<string | null> {
    this.cancel();
    this.data = data;
    this.selected = selected;
    this.composing = false;
    this.scope = data.project_parts.some((p) => p.key === selected)
      ? { source: 'project' }
      : { source: 'all' };
    this.search.value = '';
    this.focus = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    this.render();
    const result = new Promise<string | null>((resolve) => {
      this.resolve = resolve;
    });
    this.dialog.showModal();
    this.search.focus();
    return result;
  }
  cancel() {
    this.finish(null);
  }
  private finish(key: string | null) {
    const resolve = this.resolve;
    this.resolve = null;
    if (this.dialog.open) this.dialog.close();
    if (!resolve) return;
    resolve(key);
    if (this.focus?.isConnected) this.focus.focus();
  }
  private controls() {
    const part = [...(this.data?.parts ?? []), ...(this.data?.project_parts ?? [])].find(
      (p) => p.key === this.selected,
    );
    this.label.textContent = part
      ? `${part.manufacturer} · ${part.order_code}${this.data?.numbers[part.key] ? ` · Revision ${this.data.numbers[part.key]}` : ''}`
      : 'Choose an MFP';
    this.select.disabled = this.composing || !part;
    this.close.disabled = this.composing;
    this.tree.controls(this.composing);
    this.results.controls(this.composing, this.composing);
  }
  private render() {
    if (!this.data) return;
    this.results.setData(this.data);
    const query = this.search.value.toLocaleLowerCase();
    const matches = (p: ManufacturerPart) => this.results.matches(p, query);
    this.tree.render(this.data, this.scope, matches, !!query);
    const rows = (
      this.scope.source === 'project' ? this.data.project_parts : this.data.parts
    ).filter((p) => manufacturerInScope(p, this.data!, this.scope) && matches(p));
    this.results.update(rows, this.data, this.selected || null);
    this.controls();
  }
}
