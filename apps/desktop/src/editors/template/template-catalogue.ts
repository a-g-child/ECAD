/** Browse exact saved revisions without switching the open template draft. */
import type { SavedTemplateRow, TemplateView } from '../../bridge/types';
import { catalogueItemMenu } from '../../shared/controls/catalogue-item-menu';
import { distinctChoiceLabels } from '../../shared/controls/choice-labels';
import { dialogFrame } from '../../shared/controls/dialog-frame';
import { selectTreeItem, treeItem } from '../../shared/controls/tree-item';
import { treeIcon } from '../../shared/controls/tree-icon';
import { commandButton, element } from '../../shared/controls/ui';

export class TemplateCatalogue {
  readonly root = element('section', 'template-catalogue');
  private search = element('input', 'property-input');
  private tree = element('nav', 'template-catalogue-tree');
  private create = commandButton('New template', 'add', 'New template');
  private open = commandButton('Open selected template', 'open', 'Open');
  private duplicate = commandButton('Duplicate selected template', 'duplicate', '');
  private remove = commandButton('Delete library template', 'delete', '');
  private view: TemplateView | null = null;
  private selected = '';
  private active = '';
  private reviewing: { definition: string; revisions: string; dialog: HTMLDialogElement } | null =
    null;
  private locked = false;
  private collapsed = new Set<string>();
  private menu = catalogueItemMenu<SavedTemplateRow>(
    'Template actions',
    (row) => {
      this.select(row.key);
      return !this.locked;
    },
    () => [this.open, this.duplicate, this.remove],
  );

  constructor(
    private operation: (id: string, key?: string) => void,
    private showSelection?: (row?: SavedTemplateRow) => void,
  ) {
    this.tree.setAttribute('aria-label', 'Saved templates');
    this.search.type = 'search';
    this.search.placeholder = 'Search templates';
    this.search.setAttribute('aria-label', this.search.placeholder);
    this.search.oninput = () => this.render();
    const toolbar = element('div', 'template-catalogue-actions');
    this.create.onclick = () => this.operation('template.new');
    this.open.onclick = () => this.operation('template.open', this.selected);
    this.duplicate.onclick = () => this.operation('template.duplicate', this.selected);
    this.remove.onclick = () => this.confirmDelete();
    toolbar.append(this.create, this.open, this.duplicate, this.remove);
    this.root.append(this.search, this.tree, toolbar, this.menu.menu);
  }
  focus() {
    this.search.focus();
  }
  lock(locked: boolean) {
    this.locked = locked;
    this.buttons();
  }
  update(view: TemplateView) {
    this.view = view;
    if (
      this.reviewing &&
      (view.dirty ||
        view.pending ||
        this.familyRevisions(this.reviewing.definition).join(',') !== this.reviewing.revisions)
    ) {
      this.reviewing.dialog.close();
    }
    const revision = view.published?.split(' / ')[1];
    const active = revision ? `saved:${view.definition}:${revision}:${view.selected}` : '';
    if (active !== this.active) this.selected = active;
    this.active = active;
    this.render();
  }
  private buttons() {
    const row = this.view?.catalog.find((r) => r.key === this.selected);
    this.create.disabled = this.locked || !this.view || this.view.dirty || this.view.pending;
    this.open.disabled = this.create.disabled || !row;
    this.duplicate.disabled = this.open.disabled;
    this.remove.disabled = this.open.disabled || row?.source === 'Project';
  }
  private select(key: string) {
    if (key !== this.selected && this.menu.menu.open) this.menu.menu.close();
    this.selected = key;
    this.showSelection?.(this.view?.catalog.find((r) => r.key === key));
    for (const node of this.tree.querySelectorAll<HTMLButtonElement>('[data-template-key]'))
      selectTreeItem(node, node.dataset.templateKey === key);
    this.buttons();
  }
  private branch(key: string, name: string, parent: HTMLElement) {
    const details = element('details', 'tree-branch');
    details.open = !!this.search.value || !this.collapsed.has(key);
    const summary = element('summary');
    summary.append(treeIcon('folder'), element('span', 'tree-label', name));
    summary.onclick = () => {
      if (details.open) this.collapsed.add(key);
      else this.collapsed.delete(key);
    };
    details.append(summary);
    parent.append(details);
    return details;
  }
  private render() {
    const query = this.search.value.trim().toLowerCase();
    const scroll = this.tree.scrollTop;
    this.tree.replaceChildren();
    const entries = [...(this.view?.catalog ?? [])].sort(
      (a, b) =>
        a.family.localeCompare(b.family) ||
        a.label.localeCompare(b.label) ||
        Number(b.publication_number) - Number(a.publication_number) ||
        a.key.localeCompare(b.key),
    );
    const labels = distinctChoiceLabels(
      entries.map(
        (r) => r.label + (r.publication_number ? ' · Revision ' + r.publication_number : ''),
      ),
    );
    const groups = new Map<string, HTMLDetailsElement>();
    const families = new Map<string, HTMLDetailsElement>();
    const sizes = new Map<string, number>();
    for (const row of entries) {
      const group = row.source === 'Project' ? 'In this project' : 'My library';
      const key = group + row.definition;
      sizes.set(key, (sizes.get(key) ?? 0) + 1);
    }
    let first = '';
    let found = false;
    entries.forEach((row, index) => {
      const group = row.source === 'Project' ? 'In this project' : 'My library';
      if (!`${labels[index]} ${row.family} ${group} ${row.source}`.toLowerCase().includes(query))
        return;
      if (!groups.has(group)) groups.set(group, this.branch(group, group, this.tree));
      let parent = groups.get(group)!;
      const key = group + row.definition;
      if (sizes.get(key)! > 1) {
        if (!families.has(key)) families.set(key, this.branch(key, row.family, parent));
        parent = families.get(key)!;
      }
      const button = treeItem(labels[index], 'sheet', parent === groups.get(group) ? 1 : 2);
      button.dataset.templateKey = row.key;
      button.title = labels[index] + ' · ' + row.source;
      button.onclick = () => this.select(row.key);
      button.ondblclick = () => this.open.click();
      button.onkeydown = (event) => {
        if (event.key === 'Enter' && !event.repeat) {
          event.preventDefault();
          this.select(row.key);
          this.open.click();
        }
      };
      this.menu.bind(button, row);
      parent.append(button);
      if (!first) first = row.key;
      if (row.key === this.selected) found = true;
    });
    if (!first)
      this.tree.append(
        element('p', 'tree-empty', query ? 'No matching templates' : 'No saved templates'),
      );
    this.select(found ? this.selected : first);
    this.tree.scrollTop = scroll;
  }
  private familyRevisions(definition: string) {
    return [
      ...new Set(
        this.view?.catalog
          .filter((row) => row.definition === definition && row.source !== 'Project')
          .map((row) => row.revision),
      ),
    ].sort();
  }
  confirmDelete(host = this.root) {
    const row = this.view?.catalog.find((r) => r.key === this.selected);
    if (!row || row.source === 'Project' || this.view?.dirty || this.view?.pending) {
      this.focus();
      return;
    }
    const revisions = this.familyRevisions(row.definition);
    const count = revisions.length;
    const dialog = element('dialog', 'settings-dialog');
    this.reviewing = { definition: row.definition, revisions: revisions.join(','), dialog };
    dialog.setAttribute('aria-label', 'Delete template');
    const cancel = commandButton('Cancel', 'undo');
    const remove = commandButton('Delete template', 'delete');
    dialog.append(
      element('h2', '', 'Delete template?'),
      element(
        'p',
        '',
        `Permanently delete “${row.family}” and ${count === 1 ? 'its library revision' : 'all ' + count + ' library revisions'}? Projects keep their saved copies.`,
      ),
      element('div', 'settings-actions'),
    );
    dialogFrame(dialog, 'delete', remove, cancel);
    cancel.autofocus = true;
    cancel.onclick = () => dialog.close();
    remove.onclick = () => {
      dialog.close();
      this.operation('template.library.delete', row.key);
    };
    dialog.onclose = () => {
      if (this.reviewing?.dialog === dialog) this.reviewing = null;
      dialog.remove();
    };
    host.append(dialog);
    dialog.showModal();
  }
}
