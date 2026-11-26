import { catalogueInspector } from '../../shared/controls/catalogue-inspector';
import { CatalogueTags } from '../../shared/controls/catalogue-tags';
import { catalogueCategories } from '../../shared/controls/catalogue-categories';
import { resizeCataloguePanes } from '../../shared/controls/catalogue-panes';
import { LibraryResults } from './library-results';
/** Reusable browser content; the first host uses a dialog, and native detachment follows separately. */
import type {
  Context,
  Snapshot,
  Reply,
  SymbolLibraryData,
  LibraryRevision,
} from '../../bridge/types';
import { propertySection } from '../../shared/controls/property-sections';
import { commandButton, element } from '../../shared/controls/ui';
import { send, inputId, errorText } from '../../bridge/transport';
import { SymbolBodyPreview } from '../sheet/symbol-body-preview';
import {
  LibraryTree,
  categoryPath,
  inScope,
  matches,
  rowKey,
  type LibraryScope,
} from './library-tree';
export class SymbolLibraryBrowser {
  readonly root = element('section', 'symbol-library-browser');
  private search = element('input', 'library-search');
  private tree: LibraryTree;
  private results: LibraryResults;
  private preview = new SymbolBodyPreview();
  private detailTitle = element('strong');
  private modified = element('span', 'pane-tag', 'Unsaved changes');
  private categoryModified = element('span', 'pane-tag', 'Unsaved changes');
  private resultCount: (count: number) => void = () => {};
  private message = element('p', 'settings-note');
  private error = element('p', 'settings-error');
  private buttons = new Map<string, HTMLButtonElement>();
  private category = element('select');
  private description = element('textarea');
  private tags = new CatalogueTags(() => this.markPending('details'), 'Symbol tags', true);
  private categoryName = element('input');
  private categoryParent = element('select');
  private categoryId = element('select');
  private data: SymbolLibraryData | null = null;
  private selected: LibraryRevision | null = null;
  private scope: LibraryScope = { source: 'all' };
  private context: Context | null = null;
  private snapshot: Snapshot | null = null;
  private busy = false;
  private detailsDirty = false;
  private categoryDirty = false;
  private recoveryPending = false;
  private refreshQueued = false;
  private publication = false;
  private placing = false;
  constructor(
    private owner: {
      apply: (reply: Reply) => Promise<void>;
      close: () => void;
      context: () => Context;
    },
  ) {
    this.search.placeholder = 'Search symbols, categories, tags and pins';
    this.search.setAttribute('aria-label', 'Search symbol library');
    this.search.addEventListener('input', () => this.render());
    this.tree = new LibraryTree(
      (scope) => {
        this.scope = scope;
        this.render();
      },
      (row) => {
        this.selectRow(row);
      },
    );
    this.results = new LibraryResults(this.search, {
      count: (n) => this.resultCount(n),
      select: (row) => this.selectRow(row),
      edit: (row) => {
        if (this.selectRow(row)) {
          const action = this.placing ? 'library.symbols.place' : 'library.symbols.edit';
          if (!this.buttons.get(action)?.disabled) void this.mutate(action);
        }
      },
    });
    const bar = element('div', 'symbol-library-toolbar');
    const revisions = propertySection('Revision actions', true);
    const revisionActions = element('div', 'symbol-action-row');
    const metadataActions = element('div');
    const categoryActions = element('div', 'symbol-action-row');
    revisions.append(revisionActions);
    for (const [target, action, label, glyph, caption] of [
      [bar, 'library.symbols.new', 'New symbol', 'add', ''],
      [bar, 'library.symbols.edit', 'Edit revision', 'revisions', 'Edit revision'],
      [bar, 'library.symbols.duplicate', 'Duplicate', 'duplicate', ''],
      [bar, 'library.symbols.place', 'Place symbol', 'symbols', 'Place symbol'],
      [
        metadataActions,
        'symbol.library.publish',
        'Save current draft to library',
        'save',
        'Publish draft',
      ],
      [
        revisionActions,
        'library.symbols.import',
        'Add project revision to library',
        'add',
        'Add to library',
      ],
      [
        revisionActions,
        'library.symbols.recommend',
        'Recommend revision',
        'revisions',
        'Recommend',
      ],
      [revisionActions, 'library.symbols.remove', 'Remove symbol', 'delete', 'Remove'],
      [revisionActions, 'library.symbols.restore', 'Restore symbol', 'redo', 'Restore'],
      [bar, 'library.symbols.reload', 'Reload library', 'reload', ''],
    ] as const) {
      const button = commandButton(label, glyph, caption);
      button.dataset.libraryAction = action;
      button.addEventListener('click', () => void this.mutate(action));
      this.buttons.set(action, button);
      target.append(button);
    }
    const field = (name: string, node: HTMLElement) => {
      node.setAttribute('aria-label', name);
      const label = element('label', 'library-field');
      label.append(element('span', '', name), node);
      return label;
    };
    const save = commandButton('Save symbol details', 'save', 'Save details');
    save.addEventListener('click', () => void this.mutate('library.symbols.metadata'));
    this.buttons.set('library.symbols.metadata', save);
    for (const input of [this.category, this.description])
      input.addEventListener('input', () => {
        this.markPending('details');
      });
    const revert = commandButton('Revert symbol details', 'undo', 'Revert');
    revert.addEventListener('click', () => void this.revertFields());

    const heading = element('div', 'pane-header');
    heading.append(this.detailTitle, this.modified);
    this.modified.setAttribute('role', 'status');
    const metadata = propertySection('Symbol details', true);
    metadataActions.append(save, revert);
    metadata.append(
      field('Symbol category', this.category),
      field('Symbol description', this.description),
      this.tags.root,
    );
    const details = catalogueInspector(
      'symbol-library-details',
      [heading, this.preview.root, metadata, revisions],
      metadataActions,
    );
    const categories = element('section', 'library-category-editor');
    for (const field of [this.categoryName, this.categoryParent])
      field.addEventListener('input', () => this.markPending('category'));
    const categoryRevert = commandButton('Revert category fields', 'undo', 'Revert');
    categoryRevert.addEventListener('click', () => void this.revertFields());
    const categorySave = commandButton('Save category', 'save', 'Save category');
    categorySave.addEventListener('click', () => void this.mutate('library.symbols.category'));
    const categoryRemove = commandButton(
      'Remove empty category',
      'delete',
      'Remove empty category',
    );
    categoryRemove.addEventListener(
      'click',
      () => void this.mutate('library.symbols.category_remove'),
    );
    this.buttons.set('library.symbols.category', categorySave);
    this.buttons.set('library.symbols.category_remove', categoryRemove);
    this.categoryId.addEventListener('change', () => {
      const c = this.data?.categories.find((c) => c.id === this.categoryId.value);
      this.categoryName.value = c?.name ?? '';
      this.categoryParent.value = c?.parent ?? '';
      this.controls();
    });
    categoryActions.append(categorySave, categoryRemove, categoryRevert);
    categories.append(
      field('Edit category', this.categoryId),
      field('Category name', this.categoryName),
      field('Parent category', this.categoryParent),
      categoryActions,
    );
    const side = element('div', 'symbol-library-sidebar');
    const categoryHeader = catalogueCategories(
      this.tree.root,
      categories,
      this.categoryId,
      this.categoryName,
      this.categoryParent,
      categoryRemove,
      'Manage categories',
    );
    categoryHeader.querySelector('h3')!.append(this.categoryModified);
    side.append(categoryHeader, this.tree.root, categories);
    const body = element('div', 'symbol-library-content');
    body.append(side, this.results.root, details);
    resizeCataloguePanes(body, 'symbol');
    this.root.append(bar, body, this.message, this.error);
  }
  async open(context: Context, snapshot: Snapshot, publish = false, placing = false) {
    this.placing = placing;
    this.detailsDirty = false;
    this.categoryDirty = false;
    this.publication = publish;
    if (publish) {
      this.selected = null;
      this.category.value = '';
      this.description.value = '';
      this.tags.bind([], []);
    }
    this.context = structuredClone(context);
    this.snapshot = snapshot;
    this.error.textContent = '';
    await this.query();
    if (publish) {
      const key = snapshot.symbol_editor?.published;
      const saved =
        this.data?.revisions.find((r) => r.source === 'library' && r.body.key === key) ??
        this.data?.revisions.find(
          (r) => r.source === 'library' && r.definition === key?.split(':')[0],
        );
      this.category.value = saved?.category ?? '';
      this.description.value = saved?.description ?? '';
      this.tags.bind(this.data?.revisions ?? [], saved?.tags ?? []);
    }
    this.search.focus();
  }
  /** Refresh a modeless host without discarding search, selection or raw pending fields. */
  async refresh(context: Context | null, snapshot: Snapshot) {
    this.context = context ? structuredClone(context) : null;
    if (this.snapshot?.symbol_tab?.session !== snapshot.symbol_tab?.session)
      this.publication = false;
    this.snapshot = snapshot;
    if (this.busy) {
      this.refreshQueued = true;
      return;
    }
    await this.query();
  }
  browse(placing = false) {
    this.placing = placing;
    if (!this.detailsDirty && !this.categoryDirty) this.publication = false;
    this.controls();
  }
  showError(message: string) {
    this.error.textContent = message;
  }
  private markPending(kind: 'details' | 'category') {
    if (kind === 'details') {
      if (this.detailsDirty) return;
      this.detailsDirty = true;
    } else {
      if (this.categoryDirty) return;
      this.categoryDirty = true;
    }
    this.controls();
    void send({
      type: 'symbol_library',
      request: { operation: 'pending', pending: true, input: inputId() },
    }).catch((e) => {
      this.error.textContent = errorText(e);
    });
  }
  private async revertFields() {
    if (this.busy) return;
    this.busy = true;
    this.controls();
    try {
      await send({
        type: 'symbol_library',
        request: { operation: 'pending', pending: false, input: inputId() },
      });
      this.detailsDirty = false;
      this.categoryDirty = false;
      this.recoveryPending = false;
      this.error.textContent = '';
      const category = this.data?.categories.find((c) => c.id === this.categoryId.value);
      this.categoryName.value = category?.name ?? '';
      this.categoryParent.value = category?.parent ?? '';
      this.render();
    } catch (e) {
      this.error.textContent = errorText(e);
    } finally {
      this.busy = false;
      this.controls();
      if (this.refreshQueued) {
        this.refreshQueued = false;
        void this.refresh(this.context, this.snapshot!);
      }
    }
  }
  canClose() {
    if (this.busy || this.detailsDirty || this.categoryDirty || this.recoveryPending) {
      this.error.textContent = this.busy
        ? 'Wait for the library operation to finish.'
        : 'Save or revert pending library fields before closing.';
      return false;
    }
    return true;
  }
  private async query() {
    this.busy = true;
    this.controls();
    try {
      const reply = await send({ type: 'symbol_library', request: { operation: 'query' } });
      if (!reply.symbol_library) throw new Error('Missing symbol catalogue');
      this.data = reply.symbol_library;
      this.recoveryPending = this.data.pending && !this.detailsDirty && !this.categoryDirty;
      if (this.recoveryPending)
        this.error.textContent =
          'Library fields were interrupted. Revert symbol details or category fields to clear the pending guard.';
      this.render();
    } catch (e) {
      this.error.textContent = errorText(e);
    } finally {
      this.busy = false;
      this.controls();
      if (this.refreshQueued) {
        this.refreshQueued = false;
        void this.refresh(this.context, this.snapshot!);
      }
    }
  }
  private controls() {
    const r = this.selected,
      library = r?.source === 'library';
    this.detailTitle.textContent = this.publication
      ? this.snapshot?.symbol_editor?.name || 'Current draft'
      : (r?.body.name ?? 'Symbol details');
    this.modified.hidden = !this.detailsDirty;
    this.categoryModified.textContent = this.categoryDirty ? 'Unsaved changes' : '';
    this.categoryModified.hidden = !this.categoryDirty;
    this.buttons.get('symbol.library.publish')!.hidden = !this.publication;
    const edit = this.buttons.get('library.symbols.edit')!;
    const editLabel = r?.source === 'builtin' ? 'Edit a copy' : 'Edit revision';
    edit.lastChild!.textContent = editLabel;
    edit.setAttribute('aria-label', editLabel);
    edit.title = r?.source === 'builtin' ? 'Edit your own copy of this built-in symbol' : editLabel;
    this.buttons.get('library.symbols.place')!.classList.toggle('primary', this.placing);
    const allowed = (id: string) => {
      if (
        id === 'library.symbols.new' ||
        id === 'library.symbols.reload' ||
        id === 'library.symbols.category'
      )
        return true;
      if (id === 'symbol.library.publish')
        return (
          this.publication &&
          !!this.snapshot?.symbol_editor &&
          this.snapshot.symbol_editor.issues.length === 0
        );
      if (id === 'library.symbols.category_remove') return !!this.categoryId.value;
      if (!r) return false;
      if (id === 'library.symbols.edit') return true;
      if (id === 'library.symbols.place')
        return !r.removed && !this.context?.editor && !!this.context?.view;
      if (id === 'library.symbols.import') return r.source === 'project';
      if (id === 'library.symbols.duplicate') return true;
      if (id === 'library.symbols.remove') return library && !r.removed;
      if (id === 'library.symbols.restore') return library && r.removed;
      return library;
    };
    for (const [id, b] of this.buttons)
      b.disabled =
        this.busy ||
        !this.data ||
        !this.context ||
        this.recoveryPending ||
        (this.categoryDirty && id !== 'library.symbols.category') ||
        (this.detailsDirty &&
          ![
            'symbol.library.publish',
            'library.symbols.metadata',
            'library.symbols.import',
          ].includes(id)) ||
        !allowed(id);
    this.categoryId.disabled =
      this.busy || this.detailsDirty || this.categoryDirty || this.recoveryPending;
    this.categoryName.disabled = this.categoryParent.disabled =
      this.busy || this.detailsDirty || this.recoveryPending;
    for (const field of [this.category, this.description, this.tags])
      field.disabled =
        this.busy ||
        this.categoryDirty ||
        this.recoveryPending ||
        !(library || r?.source === 'project' || !!this.snapshot?.symbol_editor);
  }
  private selectRow(row: LibraryRevision) {
    if (this.detailsDirty || this.categoryDirty || this.recoveryPending || this.busy) {
      this.error.textContent = 'Save or revert pending library fields first.';
      return false;
    }
    this.selected = row;
    this.render();
    return true;
  }
  private render() {
    if (!this.data) return;
    const data = this.data;
    if (this.scope.category && !data.categories.some((c) => c.id === this.scope.category))
      this.scope = { source: 'library' };
    if (this.selected)
      this.selected = data.revisions.find((r) => rowKey(r) === rowKey(this.selected!)) ?? null;
    this.tree.render(data, this.search.value, this.selected ? rowKey(this.selected) : '');
    const rows = data.revisions.filter(
      (r) => inScope(data, r, this.scope) && matches(data, r, this.search.value),
    );
    this.resultCount = (definitionCount) => {
      this.message.textContent = `${this.context?.sheet ? `Place in ${this.snapshot?.sheets.find((s) => s.id === this.context?.sheet)?.title ?? 'selected sheet'} · ` : 'Return to a drawing sheet to place · '}${definitionCount} symbols · ${rows.length} revisions · ${this.scope.source}${this.scope.category ? ` / ${categoryPath(data, this.scope.category)}` : ''}`;
    };
    this.results.render(data, rows, this.selected, JSON.stringify([this.scope, this.search.value]));
    const options = (select: HTMLSelectElement, first: string) => {
      const keep = select.value;
      select.replaceChildren(element('option', '', first));
      select.firstElementChild!.setAttribute('value', '');
      for (const c of data.categories.sort((a, b) =>
        categoryPath(data, a.id).localeCompare(categoryPath(data, b.id)),
      )) {
        const o = element('option', '', categoryPath(data, c.id));
        o.value = c.id;
        select.append(o);
      }
      select.value = [...select.options].some((o) => o.value === keep) ? keep : '';
    };
    options(this.category, 'Uncategorised');
    options(this.categoryParent, 'Root');
    options(this.categoryId, 'New category');
    if (this.selected && !this.detailsDirty) {
      this.category.value = this.selected.category ?? '';
      this.description.value = this.selected.description;
      this.tags.bind(data.revisions, this.selected.tags);
    }
    this.preview.render(
      this.selected?.body,
      false,
      this.selected
        ? `${this.selected.source} · ${this.selected.number ? `Revision ${this.selected.number}` : 'Exact saved revision'}${this.selected.recommended ? ' · Recommended' : ''}`
        : undefined,
    );

    this.message.title = data.path;
    this.controls();
  }
  private async mutate(action: string) {
    if (this.busy || !this.context) return;
    if (this.recoveryPending || (this.categoryDirty && action !== 'library.symbols.category')) {
      this.error.textContent = 'Save or revert pending library fields first.';
      return;
    }
    if (
      this.detailsDirty &&
      !['symbol.library.publish', 'library.symbols.metadata', 'library.symbols.import'].includes(
        action,
      )
    ) {
      this.error.textContent = 'Save or revert symbol details first.';
      return;
    }
    const r = this.selected;
    let values: Record<string, unknown> = { key: r?.body.key, source: r?.source };
    if (action === 'library.symbols.category')
      values = {
        id: this.categoryId.value || null,
        parent: this.categoryParent.value || null,
        name: this.categoryName.value,
      };
    if (action === 'library.symbols.category_remove') values = { id: this.categoryId.value };
    if (
      ['symbol.library.publish', 'library.symbols.metadata', 'library.symbols.import'].includes(
        action,
      )
    )
      values = {
        ...values,
        category: this.category.value || null,
        description: this.description.value,
        tags: this.tags.value(),
      };
    this.busy = true;
    this.error.textContent = '';
    this.controls();
    try {
      const reply = await send({
        type: 'symbol_library',
        request: { operation: 'mutate', action, context: this.context, values, input: inputId() },
      });
      const handoff = [
        'library.symbols.edit',
        'library.symbols.new',
        'library.symbols.duplicate',
        'library.symbols.place',
      ].includes(action);
      if (handoff) {
        this.publication = false;
        this.owner.close();
      }
      if (reply.snapshot) {
        await this.owner.apply(reply);
        this.snapshot = reply.snapshot;
        this.context = this.owner.context();
      }
      this.detailsDirty = false;
      this.categoryDirty = false;
      this.recoveryPending = false;
      if (reply.symbol_library) {
        this.data = reply.symbol_library;
        this.render();
      }
    } catch (e) {
      this.error.textContent = errorText(e);
    } finally {
      this.busy = false;
      this.controls();
      if (this.refreshQueued) {
        this.refreshQueued = false;
        void this.refresh(this.context, this.snapshot!);
      }
    }
  }
}
