import { catalogueItemMenu } from '../shared/controls/catalogue-item-menu';
import { catalogueInspector } from '../shared/controls/catalogue-inspector';
import { catalogueCategories } from '../shared/controls/catalogue-categories';
import { resizeCataloguePanes } from '../shared/controls/catalogue-panes';
/** Persistent cable explorer; library publication and project cable creation have distinct lifetimes. */
import { closeButton, commandButton, element } from '../shared/controls/ui';
import { send, inputId, errorText } from '../bridge/transport';
import type { Context, Reply } from '../bridge/types';
import type { CableLibraryData, LibraryCable } from '../bridge/cable-library-types';
import { CableFields } from '../editors/cable-library/cable-fields';
import {
  CableBrowserTree,
  categoryPath,
  inCategory,
  matchesCable,
  currentCableTypes,
} from '../editors/cable-library/cable-browser-tree';
import { CableResults } from '../editors/cable-library/cable-results';
export class CableLibrary {
  private workspace = element('main', 'cable-library-workspace');
  private returnFocus: HTMLElement | null = null;
  private heading = element('strong');
  private modified = element('span', 'pane-tag');
  private search = element('input', 'library-search');
  private itemMenu = catalogueItemMenu<LibraryCable>(
    'Cable type actions',
    (row) => !this.busy && !this.composing && this.select(row),
    () => ['use', 'duplicate', 'revise', 'remove', 'restore'].map((id) => this.buttons.get(id)!),
  );
  private results = new CableResults(this.search, (row) => this.select(row), this.itemMenu.bind);
  private revisions = element('select', 'property-input');
  private note = element('p', 'settings-note');
  private error = element('p', 'settings-error');
  private tree: CableBrowserTree;
  private fields: CableFields;
  private data: CableLibraryData | null = null;
  private selected: LibraryCable | null = null;
  private scope = 'all';
  private dirty: 'cable' | 'category' | 'interrupted' | null = null;
  private busy = false;
  private composing = false;
  private creating = false;
  private buttons = new Map<string, HTMLButtonElement>();
  private categoryId = element('select', 'property-input');
  private categoryName = element('input', 'property-input');
  private categoryParent = element('select', 'property-input');
  get active() {
    return !this.workspace.hidden;
  }
  constructor(
    private owner: {
      app: HTMLElement;
      context: () => Context | null;
      closeWindow?: () => Promise<void>;
      apply: (reply: Reply) => Promise<void>;
      changed: () => void;
      canUse: () => boolean;
    },
  ) {
    this.workspace.hidden = true;
    this.workspace.setAttribute('aria-label', 'Cable library');
    this.error.setAttribute('role', 'alert');
    this.tree = new CableBrowserTree(
      (scope) => {
        this.scope = scope;
        this.renderResults();
      },
      (row) => this.select(row),
      this.itemMenu.bind,
    );
    this.fields = new CableFields(
      () => this.pending('cable'),
      (message) => {
        this.error.textContent = message;
      },
    );
    const header = element('div', 'pane-header');
    const close = closeButton('Close cable library');
    this.buttons.set('close', close);
    close.addEventListener('click', () => {
      if (!this.dirty && !this.busy) {
        this.close();
        this.owner.changed();
      }
    });
    header.append(element('strong', '', 'Cable library'), close);
    const toolbar = element('div', 'symbol-library-toolbar');
    toolbar.append(
      this.button(
        'new',
        commandButton('New cable type', 'add'),
        () => void this.mutate('new', { kind: 'empty' }),
      ),
      this.button(
        'reload',
        commandButton('Reload cable library', 'reload', ''),
        () => void this.mutate('reload', { kind: 'empty' }),
      ),
      this.button(
        'use',
        commandButton('Create cable from type…', 'cable'),
        () => void this.mutate('use', { kind: 'selected', key: this.selected?.key }),
      ),
    );
    this.buttons.get('use')!.classList.add('primary', 'cable-create');
    this.search.setAttribute('aria-label', 'Search cable library');
    this.search.placeholder = 'Search cables, tags, categories and properties';
    this.search.addEventListener('input', () => this.renderResults());
    this.revisions.setAttribute('aria-label', 'Cable revision');
    this.revisions.addEventListener('change', () => {
      const row = this.data?.revisions.find((r) => r.key === this.revisions.value);
      if (row) this.select(row);
    });
    const sidebar = element('aside', 'cable-library-sidebar');
    const editor = this.categoryControls();
    const categories = catalogueCategories(
      this.tree.root,
      editor,
      this.categoryId,
      this.categoryName,
      this.categoryParent,
      this.buttons.get('category_remove')!,
      'Manage cable categories',
    );
    sidebar.append(categories, this.tree.root, editor);
    const actions = element('div', 'settings-actions');
    actions.append(
      this.button(
        'save',
        commandButton('Save cable to library', 'save', 'Save'),
        () => void this.mutate('save', this.fields.value(this.selected?.key ?? null)),
      ),
      this.button(
        'revert',
        commandButton('Revert library fields', 'undo', 'Revert'),
        () => void this.revert(),
      ),
    );
    const itemActions = element('div', 'symbol-action-row');
    itemActions.append(
      this.button(
        'duplicate',
        commandButton('Duplicate cable type', 'duplicate', 'Duplicate'),
        () => void this.mutate('duplicate', { kind: 'selected', key: this.selected?.key }),
      ),
      this.button(
        'revise',
        commandButton('New cable revision', 'add', 'New revision'),
        () => void this.mutate('revise', this.fields.value(this.selected?.key ?? null)),
      ),
      this.button(
        'remove',
        commandButton('Remove cable type', 'delete', 'Remove'),
        () => void this.mutate('remove', { kind: 'selected', key: this.selected?.key }),
      ),
      this.button(
        'restore',
        commandButton('Restore cable type', 'redo', 'Restore'),
        () => void this.mutate('restore', { kind: 'selected', key: this.selected?.key }),
      ),
    );
    const detailHeader = element('div', 'pane-header');
    detailHeader.append(this.heading, this.modified);
    const details = catalogueInspector(
      'cable-library-inspector',
      [detailHeader, this.revisions, itemActions, this.fields.root],
      actions,
    );
    const content = element('div', 'cable-library-content');
    content.append(sidebar, this.results.root, details);
    resizeCataloguePanes(content, 'cable');
    this.workspace.append(header, toolbar, content, this.note, this.error, this.itemMenu.menu);
    this.workspace.addEventListener('keydown', (event) => {
      if (event.key !== 'Escape' || event.defaultPrevented || event.isComposing || this.composing)
        return;
      event.preventDefault();
      if (!this.dirty && !this.busy && !this.composing) {
        this.close();
        this.owner.changed();
      } else this.error.textContent = 'Save or revert library fields before closing.';
    });
    this.workspace.addEventListener('compositionstart', () => {
      this.composing = true;
      this.controls();
    });
    this.workspace.addEventListener('compositionend', () => {
      this.composing = false;
      this.controls();
    });
    document.body.append(this.workspace);
  }
  showError(message: string) {
    this.error.textContent = message;
  }
  updateContext() {
    this.controls();
  }
  private close() {
    if (this.owner.closeWindow) {
      void this.owner.closeWindow().catch((e) => this.showError(errorText(e)));
      return;
    }
    this.workspace.hidden = true;
    this.owner.app.inert = false;
    if (this.returnFocus?.isConnected && this.returnFocus !== document.body)
      this.returnFocus.focus({ preventScroll: true });
    else this.owner.app.querySelector<HTMLElement>('.ribbon-tab[aria-selected="true"]')?.focus();
    this.returnFocus = null;
  }
  open(data: CableLibraryData, create = false) {
    if (this.dirty) {
      this.error.textContent = 'Save or revert library fields first.';
      return;
    }
    this.data = data;
    if (!this.active) {
      this.returnFocus =
        document.activeElement instanceof HTMLElement ? document.activeElement : null;
      if (!this.owner.closeWindow) this.owner.app.inert = true;
      this.workspace.hidden = false;
    }
    if (create) this.newEntry();
    else
      this.select(
        data.revisions.find((r) => r.key === data.selected) ??
          currentCableTypes(data.revisions).find((r) => !r.removed) ??
          null,
      );
    if (data.pending) {
      this.dirty = 'interrupted';
      this.showError('Library editing was interrupted. Revert the fields before continuing.');
    }
    this.bindCategories();
    this.renderResults();
    this.controls();
    this.owner.changed();
    if (create) this.fields.focusName();
    else this.search.focus();
  }
  private button(id: string, b: HTMLButtonElement, run: () => void) {
    b.addEventListener('click', run);
    this.buttons.set(id, b);
    return b;
  }
  private categoryControls() {
    const section = element('section', 'library-category-editor');
    for (const [label, input] of [
      ['Cable category to edit', this.categoryId],
      ['Category name', this.categoryName],
      ['Parent cable category', this.categoryParent],
    ] as const) {
      input.setAttribute('aria-label', label);
      const field = element('label', 'settings-field');
      field.append(element('span', '', label), input);
      section.append(field);
    }
    this.categoryId.addEventListener('change', () => this.chooseCategory());
    for (const n of [this.categoryName, this.categoryParent])
      n.addEventListener(n === this.categoryParent ? 'change' : 'input', () =>
        this.pending('category'),
      );
    section.append(
      this.button(
        'category',
        commandButton('Save cable category', 'save', 'Save category'),
        () =>
          void this.mutate('category', {
            kind: 'category',
            id: this.categoryId.value || null,
            name: this.categoryName.value,
            parent: this.categoryParent.value || null,
          }),
      ),
      this.button(
        'category_remove',
        commandButton('Remove empty cable category', 'delete', 'Remove empty category'),
        () =>
          void this.mutate('category_remove', {
            kind: 'remove_category',
            id: this.categoryId.value,
          }),
      ),
    );
    return section;
  }
  private bindCategories() {
    if (!this.data) return;
    const old = this.categoryId.value;
    this.categoryId.replaceChildren();
    this.categoryParent.replaceChildren();
    for (const select of [this.categoryId, this.categoryParent]) {
      const option = element(
        'option',
        '',
        select === this.categoryId ? 'New category' : 'No parent',
      );
      option.value = '';
      select.append(option);
    }
    for (const c of this.data.categories) {
      for (const select of [this.categoryId, this.categoryParent]) {
        const option = element('option', '', categoryPath(this.data.categories, c.id));
        option.value = c.id;
        select.append(option);
      }
    }
    this.categoryId.value = this.data.category_selection ?? old;
    this.chooseCategory();
  }
  private chooseCategory() {
    const c = this.data?.categories.find((c) => c.id === this.categoryId.value);
    this.categoryName.value = c?.name ?? '';
    this.categoryParent.value = c?.parent ?? '';
    this.controls();
  }
  private newEntry(source?: LibraryCable) {
    this.selected = null;
    this.creating = true;
    this.fields.bind(
      this.data!,
      source ? { ...source, name: source.name + ' (copy)' } : null,
      this.scope.length === 32 ? this.scope : null,
    );
    this.revisions.replaceChildren();
    if (source) this.pending('cable');
    this.controls();
  }
  private select(row: LibraryCable | null) {
    if (this.dirty || this.fields.loading) {
      this.error.textContent = 'Save or revert library fields before selecting another cable.';
      return false;
    }
    this.selected = row;
    this.creating = false;
    this.fields.bind(this.data!, row, null);
    this.revisions.replaceChildren();
    const revisions = this.data!.revisions.filter((r) => r.definition === row?.definition).sort(
      (a, b) => Number(b.number) - Number(a.number),
    );
    for (const r of revisions) {
      this.revisions.append(
        new Option(
          `Revision ${r.number}${r.recommended ? ' · Current' : ''} · ${r.cores} cores`,
          r.key,
        ),
      );
    }
    this.revisions.value = row?.key ?? '';
    this.renderResults();
    this.fields.root.parentElement?.scrollTo({ top: 0 });
    this.controls();
    return true;
  }
  private renderResults() {
    if (!this.data) return;
    const matching = this.data.revisions.filter((r) =>
      matchesCable(r, this.data!.categories, this.search.value),
    );
    const selected = matching.find((r) => r.key === this.selected?.key);
    const current = currentCableTypes(matching).map((row) =>
      selected?.definition === row.definition ? selected : row,
    );
    this.tree.render(this.data, this.scope, current, this.search.value);
    const rows = current.filter((r) =>
      this.scope === 'removed'
        ? r.removed
        : !r.removed &&
          (this.scope === 'all' ||
            (this.scope === 'uncategorised'
              ? !r.category
              : inCategory(this.data!.categories, r.category, this.scope))),
    );
    this.results.update(rows, this.data.categories, this.data.revisions);
    this.note.textContent =
      'Create copies the name, core count, nominal area and cable class. Choose project endpoints in the cable form.';
    this.note.title = `Local library: ${this.data.path}`;
    this.controls();
  }
  private pending(kind: 'cable' | 'category') {
    if (!this.data) return;
    if (!this.dirty) {
      this.dirty = kind;
      void send({
        type: 'cable_library',
        request: {
          operation: 'pending',
          pending: true,
          expected: this.data.token,
          input: inputId(),
        },
      }).catch((e) => {
        this.error.textContent = errorText(e);
      });
    }
    this.controls();
    this.owner.changed();
  }
  private async revert() {
    if (!this.data || this.busy || this.composing || this.fields.loading) return;
    this.busy = true;
    this.controls();
    try {
      await send({
        type: 'cable_library',
        request: {
          operation: 'pending',
          pending: false,
          expected: this.data.token,
          input: inputId(),
        },
      });
      this.dirty = null;
      this.error.textContent = '';
      this.select(
        this.selected ?? this.data.revisions.find((r) => r.key === this.data?.selected) ?? null,
      );
      this.chooseCategory();
    } catch (e) {
      this.error.textContent = errorText(e);
    } finally {
      this.busy = false;
      this.controls();
      this.owner.changed();
    }
  }
  private async mutate(operation: string, values: object) {
    if (!this.data || this.busy || this.composing || this.fields.loading) return;
    this.busy = true;
    this.error.textContent = '';
    this.controls();
    try {
      const context = this.owner.context();
      if (!context) throw new Error('Finish the active workspace operation first.');
      const reply = await send({
        type: 'cable_library',
        request: {
          operation: 'mutate',
          context: { ...context, focus: 'workspace' },
          action: `library.cables.${operation}`,
          expected: this.data.token,
          values,
          input: inputId(),
        },
      });
      this.dirty = null;
      if (reply.cable_preset) {
        if (!this.owner.closeWindow) this.close();
        await this.owner.apply(reply);
        return;
      }
      if (!reply.cable_library) throw new Error('Missing cable library response');
      this.data = reply.cable_library;
      if (operation === 'new') this.newEntry();
      else if (operation === 'duplicate')
        this.newEntry(this.data.revisions.find((r) => r.key === this.data!.selected));
      else if (operation === 'save' || operation === 'revise')
        this.select(this.data.revisions.find((r) => r.key === this.data!.selected) ?? null);
      else if (operation === 'remove' || operation === 'restore')
        this.select(this.data.revisions.find((r) => r.key === this.selected?.key) ?? null);
      else if (operation === 'reload')
        this.select(this.data.revisions.find((r) => r.key === this.selected?.key) ?? null);
      if (operation === 'category' || operation === 'category_remove') {
        if (this.creating) this.newEntry();
        else this.select(this.selected);
      }
      this.bindCategories();
      this.renderResults();
    } catch (e) {
      this.error.textContent = errorText(e);
    } finally {
      this.busy = false;
      this.controls();
      this.owner.changed();
      if (
        (operation === 'new' || operation === 'duplicate') &&
        this.creating &&
        !this.error.textContent
      )
        this.fields.focusName();
    }
  }
  private controls() {
    if (this.itemMenu.menu.open) this.itemMenu.menu.close();
    this.results.controls(this.composing);
    const context = this.owner.context();
    const locked = this.busy || this.composing || this.fields.loading;
    const interrupted = this.dirty === 'interrupted';
    const cable = this.dirty === 'cable',
      category = this.dirty === 'category';
    const historical =
      !!this.selected &&
      currentCableTypes(this.data?.revisions ?? []).find(
        (r) => r.definition === this.selected?.definition,
      )?.key !== this.selected.key;
    this.fields.controls(
      historical ||
        interrupted ||
        !context ||
        this.busy ||
        category ||
        !!this.selected?.removed ||
        (!this.selected && !this.creating),
    );
    this.revisions.disabled = locked || !!this.dirty;
    this.categoryId.disabled = locked || !!this.dirty;
    this.categoryName.disabled = this.categoryParent.disabled =
      interrupted || !context || locked || cable;
    for (const [id, button] of this.buttons)
      button.disabled =
        (interrupted && id !== 'revert') ||
        (!context && !['revert', 'close'].includes(id)) ||
        locked ||
        (!!this.dirty && !['save', 'revise', 'category', 'revert'].includes(id));
    this.buttons.get('save')!.disabled ||=
      historical || category || !!this.selected?.removed || (!this.selected && !this.creating);
    this.buttons.get('revise')!.disabled ||=
      !this.selected || historical || category || this.selected.removed;
    this.buttons.get('duplicate')!.disabled ||= !this.selected;
    this.buttons.get('category')!.disabled ||= cable;
    this.buttons.get('category_remove')!.disabled ||= !this.categoryId.value;
    this.buttons.get('revert')!.disabled ||= !this.dirty;
    this.buttons.get('remove')!.hidden = !this.selected || this.selected.removed;
    this.buttons.get('restore')!.hidden = !this.selected?.removed;
    this.buttons.get('remove')!.disabled ||= !this.selected || this.selected.removed;
    this.buttons.get('restore')!.disabled ||= !this.selected?.removed;
    this.buttons.get('use')!.disabled ||=
      !this.selected ||
      this.selected.removed ||
      !!context?.editor ||
      !this.owner.canUse() ||
      !context?.view;
    this.results.highlight(this.selected?.definition);
    this.heading.textContent =
      this.selected?.name ?? (this.creating ? 'New cable type' : 'Cable properties');
    this.modified.textContent = this.dirty ? 'Unsaved changes' : '';
    this.search.disabled = this.busy;
  }
}
