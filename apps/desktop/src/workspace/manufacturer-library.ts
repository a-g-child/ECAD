import { openSymbolPartMapping } from './symbol-part-mapping';
import {
  ManufacturerLibraryTree,
  manufacturerInScope,
  type ManufacturerScope,
} from './manufacturer-library-tree';
import { ManufacturerDetails } from './manufacturer-library-details';
import { ManufacturerResults } from './manufacturer-library-results';
/** Reusable declarations with publication separate from project import and assignment. */
import { element, closeButton, commandButton } from '../shared/controls/ui';
import { propertySection } from '../shared/controls/property-sections';
import { catalogueInspector } from '../shared/controls/catalogue-inspector';
import { resizeCataloguePanes } from '../shared/controls/catalogue-panes';
import { ManufacturerSource } from '../editors/sheet/manufacturer-part-source';
import { send, inputId, errorText } from '../bridge/transport';
import type { Context, Reply } from '../bridge/types';
import type { ManufacturerPart } from '../bridge/manufacturer-part-types';
import type { ManufacturerLibraryData } from '../bridge/manufacturer-library-types';
const identity = () => crypto.randomUUID().replaceAll('-', '');
const definition = (part: ManufacturerPart) => part.key.split(':')[0];
export class ManufacturerLibrary {
  private root = element('main', 'cable-library-workspace');
  private search = element('input', 'library-search');
  private scope: ManufacturerScope = { source: 'all' };
  private tree = new ManufacturerLibraryTree((scope) => {
    if (this.dirty || this.busy || this.composing || this.details.loading) return;
    this.scope = scope;
    this.render();
  });
  private revisionParts: ManufacturerPart[] = [];
  private revisions = element('select', 'property-input');
  private details = new ManufacturerDetails(
    () => this.edited(),
    (message) => {
      this.error.textContent = message;
    },
    () => {
      this.controls();
      this.owner.changed();
    },
  );
  private results = new ManufacturerResults(this.search, (part) => {
    if (this.dirty || this.busy || this.composing) return false;
    this.select(part);
    this.results.highlight(part.key);
    return true;
  });
  private properties = propertySection('Properties', true);
  private advanced = propertySection('Compatibility declarations (optional)');
  private source = new ManufacturerSource(
    () => this.edited(),
    () => {},
  );
  private error = element('p', 'settings-error');
  private heading = element('strong');
  private status = element('span', 'pane-tag');
  private buttons = new Map<string, HTMLButtonElement>();
  private data: ManufacturerLibraryData | null = null;
  private selected: ManufacturerPart | null = null;
  private base: string | null = null;
  private editing = false;
  private dirty = false;
  private interrupted = false;
  private busy = false;
  private composing = false;
  private returnFocus: HTMLElement | null = null;
  private pending: Promise<unknown> = Promise.resolve();
  get active() {
    return !this.root.hidden;
  }
  constructor(
    private owner: {
      app: HTMLElement;
      context: () => Context | null;
      changed: () => void;
      apply: (reply: Reply) => Promise<void>;
      closeWindow?: () => Promise<void>;
    },
  ) {
    this.root.hidden = true;
    this.root.setAttribute('aria-label', 'Manufacturer parts library');
    this.source.root.classList.add('catalogue-form');
    this.error.setAttribute('role', 'alert');
    const header = element('div', 'pane-header');
    const close = closeButton('Close manufacturer parts library');
    this.buttons.set('close', close);
    close.onclick = () => this.close();
    header.append(element('strong', '', 'Manufacturer parts library'), close);
    const toolbar = element('div', 'symbol-library-toolbar');
    toolbar.append(
      this.button('map', 'Assign to symbol', 'symbols', () => {
        const key = this.selected?.key;
        if (!key) {
          this.showError('Select a published part before opening its mapping.');
          return;
        }
        void openSymbolPartMapping(this.owner.context, undefined, key).catch((e) =>
          this.showError(errorText(e)),
        );
      }),
      this.button('new', 'New manufacturer part', 'add', () => this.begin()),
      this.button('revise', 'New part revision', 'add', () => this.begin(this.selected!, true)),
      this.button('duplicate', 'Duplicate part', 'duplicate', () => this.begin(this.selected!)),
      this.button(
        'reload',
        'Reload manufacturer library',
        'reload',
        () => void this.mutate('reload', { kind: 'empty' }),
      ),
    );
    this.search.placeholder = 'Search manufacturer, series, order code, description and source';
    this.search.setAttribute('aria-label', 'Search manufacturer parts');
    this.search.oninput = () => this.render();
    const sidebar = element('aside', 'cable-library-sidebar');
    sidebar.append(element('h3', '', 'Categories'), this.tree.root);
    const actions = element('div', 'settings-actions');
    actions.append(
      this.button('edit', 'Edit manufacturer part', 'properties', () =>
        this.begin(this.selected!, !!this.data?.parts.some((p) => p.key === this.selected?.key)),
      ),
      this.button('publish', 'Publish part revision', 'save', () => void this.publish()),
      this.button(
        'publishProject',
        'Publish project declaration',
        'save',
        () => void this.mutate('publish', { kind: 'publish_existing', key: this.selected?.key }),
      ),
      this.button('revert', 'Revert part fields', 'undo', () => void this.revert()),
      this.button(
        'import',
        'Add part to project',
        'add',
        () => void this.mutate('import', { kind: 'selected', key: this.selected?.key }),
      ),
      this.button(
        'visibility',
        'Remove or restore part',
        'delete',
        () =>
          void this.mutate('visibility', {
            kind: 'visibility',
            key: this.selected?.key,
            removed: !this.removed(),
          }),
      ),
    );
    const detailHeader = element('div', 'pane-header');
    detailHeader.append(this.heading, this.status);
    this.revisions.setAttribute('aria-label', 'Manufacturer part revision');
    this.revisions.onchange = () => {
      const part = this.revisionParts.find((p) => p.key === this.revisions.value);
      if (part) {
        this.select(part);
        this.render();
      }
    };
    this.source.catalogueLayout(this.details.identity);
    this.advanced.append(this.source.root);
    this.properties.append(this.details.identity, this.details.record.root, this.advanced);
    this.details.identity.addEventListener('change', () =>
      this.details.setKind(this.source.value().kind),
    );
    const inspector = catalogueInspector(
      'cable-library-inspector',
      [detailHeader, this.revisions, this.details.root, this.properties],
      actions,
    );
    const content = element('div', 'cable-library-content');
    content.append(sidebar, this.results.root, inspector);
    resizeCataloguePanes(content, 'manufacturer');
    const note = element(
      'p',
      'settings-note',
      'Publish saves a reusable immutable revision. Add to project bundles that exact revision; assign it separately in Electrical → Parts → Device. Existing project selections stay pinned.',
    );
    this.root.append(header, toolbar, content, note, this.error);
    this.root.addEventListener('compositionstart', () => {
      this.composing = true;
      this.controls();
    });
    this.root.addEventListener('compositionend', () => {
      this.composing = false;
      this.controls();
    });
    this.root.addEventListener('keydown', (e) => {
      if (e.key === 'Escape' && !e.isComposing && !this.composing) {
        e.preventDefault();
        this.close();
      }
    });
    document.body.append(this.root);
  }
  private button(
    id: string,
    label: string,
    icon: Parameters<typeof commandButton>[1],
    run: () => void,
  ) {
    const b = commandButton(label, icon);
    b.onclick = run;
    this.buttons.set(id, b);
    return b;
  }
  open(data: ManufacturerLibraryData) {
    this.data = data;
    if (!this.active) {
      this.returnFocus =
        document.activeElement instanceof HTMLElement ? document.activeElement : null;
      if (!this.owner.closeWindow) this.owner.app.inert = true;
      this.root.hidden = false;
    }
    this.dirty = this.interrupted = data.pending;
    this.editing = false;
    const first = data.parts[0];
    this.select(
      first ? data.parts.filter((p) => definition(p) === definition(first)).at(-1)! : null,
    );
    if (data.pending)
      this.error.textContent =
        'Library editing was interrupted. Revert the fields before continuing.';
    this.details.loadSymbols();
    this.render();
    this.owner.changed();
    this.search.focus();
  }
  private removed() {
    return !!this.selected && !!this.data?.removed.includes(definition(this.selected));
  }
  private select(part: ManufacturerPart | null) {
    if (this.dirty && !this.interrupted) {
      this.error.textContent = 'Publish or revert fields before selecting another part.';
      return;
    }
    this.selected = part;
    this.revisions.replaceChildren();
    const catalogue =
      part && this.data?.project_parts.includes(part) ? this.data.project_parts : this.data?.parts;
    this.revisionParts = (catalogue ?? [])
      .filter((p) => part && definition(p) === definition(part))
      .reverse();
    for (const p of this.revisionParts) {
      const number = this.data?.numbers[p.key];
      this.revisions.append(
        new Option(
          `${number ? `Revision ${number}` : 'Project revision'} · ${p.order_code}`,
          p.key,
        ),
      );
    }
    this.revisions.value = part?.key ?? '';
    this.editing = false;
    this.base = null;
    this.source.root.hidden = !part;
    this.details.bind(part ? this.data?.details[part.key] : undefined);
    this.details.setKind(part?.kind ?? 'device');
    if (part) this.source.bind({ new_contacts: [] }, part, false);
    this.controls();
  }
  private begin(part?: ManufacturerPart, revise = false) {
    if (this.dirty || this.busy || this.composing || this.details.loading) return;
    this.base = revise ? part!.key : null;
    const body: ManufacturerPart = part
      ? structuredClone(part)
      : {
          key: `${identity()}:${identity()}`,
          manufacturer: '',
          order_code: '',
          description: '',
          source: 'Manual entry',
          kind: 'device',
          interface: null,
          terminals: [],
        };
    if (part && !revise) {
      body.key = `${identity()}:${identity()}`;
      body.terminals = body.terminals.map((t) => ({ ...t, id: identity() }));
    }
    this.editing = true;
    this.properties.open = true;
    this.details.setKind(body.kind);
    this.details.bind(part ? this.data?.details[part.key] : undefined, !revise);
    this.source.root.hidden = false;
    this.source.bind({ new_contacts: Array.from({ length: 256 }, identity) }, body, true);
    this.edited();
    this.details.identity.querySelector<HTMLInputElement>('input')?.focus();
  }
  private edited() {
    if (!this.data) return;
    this.error.textContent = '';
    if (this.dirty) return;
    this.dirty = true;
    this.pending = send({
      type: 'manufacturer_library',
      request: { operation: 'pending', pending: true, expected: this.data.token, input: inputId() },
    }).catch((e) => {
      this.error.textContent = errorText(e);
      throw e;
    });
    void this.pending.catch(() => {});
    this.controls();
    this.owner.changed();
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
    const grouped = new Map<string, ManufacturerPart>();
    for (const p of rows) {
      const old = grouped.get(definition(p));
      if (
        !old ||
        p.key === this.selected?.key ||
        (old.key !== this.selected?.key &&
          BigInt(this.data.numbers[p.key] ?? '0') > BigInt(this.data.numbers[old.key] ?? '0'))
      )
        grouped.set(definition(p), p);
    }
    this.results.update([...grouped.values()], this.data, this.selected?.key ?? null);
    this.controls();
  }
  private async publish() {
    if (this.details.loading || this.busy || this.composing) return;
    const problem = this.source.validationError() ?? this.details.validationError();
    if (problem) {
      this.error.textContent = problem;
      return;
    }
    await this.mutate('publish', {
      kind: 'publish',
      part: this.source.value(),
      base: this.base,
      details: this.details.value(),
    });
  }
  private async revert() {
    if (!this.data || this.busy || this.composing) return;
    this.busy = true;
    this.controls();
    try {
      await this.pending.catch(() => {});
      await send({
        type: 'manufacturer_library',
        request: {
          operation: 'pending',
          pending: false,
          expected: this.data.token,
          input: inputId(),
        },
      });
      this.pending = Promise.resolve();
      this.dirty = this.interrupted = this.editing = false;
      this.error.textContent = '';
      this.select(this.selected);
      this.render();
    } catch (e) {
      this.error.textContent = errorText(e);
    } finally {
      this.busy = false;
      this.controls();
      this.owner.changed();
    }
  }
  private async mutate(operation: string, values: object) {
    if (!this.data || this.busy || this.composing) return;
    this.busy = true;
    this.error.textContent = '';
    this.controls();
    try {
      await this.pending;
      const context = this.owner.context();
      if (!context) throw new Error('Finish the active workspace operation first.');
      const reply = await send({
        type: 'manufacturer_library',
        request: {
          operation: 'mutate',
          context: { ...context, focus: 'workspace' },
          action: `library.manufacturer_parts.${operation}`,
          expected: this.data.token,
          values,
          input: inputId(),
        },
      });
      const published =
        operation === 'publish' && 'kind' in values && values.kind !== 'publish_existing'
          ? reply.manufacturer_library?.parts.at(-1)
          : this.selected;
      this.dirty = this.interrupted = this.editing = false;
      if (reply.manufacturer_library) {
        this.data = reply.manufacturer_library;
        this.select(
          published ??
            (this.selected
              ? (this.data.parts.find((p) => p.key === this.selected!.key) ?? null)
              : null),
        );
        this.render();
      } else {
        this.busy = false;
        if (!this.owner.closeWindow) this.close();
        await this.owner.apply(reply);
      }
    } catch (e) {
      this.error.textContent = errorText(e);
    } finally {
      this.busy = false;
      this.controls();
      this.owner.changed();
    }
  }
  /** Reconcile shared project/catalogue projections without replacing unfinished fields or selection. */
  refresh(data: ManufacturerLibraryData) {
    if (this.dirty || this.busy || this.composing || this.details.loading) return;
    const project = !!this.selected && !!this.data?.project_parts.includes(this.selected);
    const key = this.selected?.key;
    this.data = data;
    this.select((project ? data.project_parts : data.parts).find((p) => p.key === key) ?? null);
    this.render();
  }
  showError(message: string) {
    this.error.textContent = message;
  }
  updateContext() {
    this.controls();
  }
  private close() {
    if (this.dirty || this.busy || this.composing || this.details.loading) {
      this.error.textContent = 'Publish or revert fields before closing.';
      return;
    }
    if (this.owner.closeWindow) {
      void this.owner.closeWindow().catch((e) => this.showError(errorText(e)));
      return;
    }
    this.root.hidden = true;
    this.owner.app.inert = false;
    this.returnFocus?.focus({ preventScroll: true });
    this.owner.changed();
  }
  private controls() {
    const loading = this.details.loading;
    this.revisions.hidden = !this.selected || (this.editing && !this.base);
    this.revisions.disabled = this.dirty || this.busy || this.composing || loading || this.editing;
    this.details.controls(!this.editing || this.busy || this.interrupted, this.composing);
    this.properties.hidden =
      this.details.identity.hidden =
      this.details.record.root.hidden =
      this.details.root.hidden =
      this.advanced.hidden =
        !this.selected && !this.editing;
    for (const [id, b] of this.buttons)
      b.disabled =
        loading ||
        this.busy ||
        this.composing ||
        (this.dirty && !['publish', 'revert'].includes(id)) ||
        (!!this.data?.mapping_pending && !['map', 'close'].includes(id));
    for (const id of ['edit', 'revise', 'duplicate', 'import', 'visibility'])
      this.buttons.get(id)!.disabled ||= !this.selected;
    const saved = !!this.data?.parts.some((p) => p.key === this.selected?.key);
    for (const id of [
      'new',
      'revise',
      'duplicate',
      'edit',
      'publish',
      'publishProject',
      'import',
      'visibility',
      'reload',
    ])
      this.buttons.get(id)!.disabled ||= !this.owner.context();
    this.buttons.get('publish')!.disabled ||= !this.editing || this.interrupted;
    this.buttons.get('publishProject')!.disabled ||=
      !this.selected || !this.data?.project_parts.some((p) => p.key === this.selected?.key);
    this.buttons.get('revert')!.disabled ||= !this.dirty;
    this.buttons.get('revise')!.disabled ||= !saved || this.removed();
    this.buttons.get('edit')!.disabled ||= this.removed();
    this.buttons.get('edit')!.title = saved
      ? 'Edit this part and publish a new revision; existing project selections stay pinned.'
      : 'Edit a reusable copy of this project declaration.';
    this.buttons.get('map')!.disabled ||= !saved || this.removed() || this.editing;
    this.buttons.get('visibility')!.disabled ||= !saved;
    this.buttons.get('import')!.disabled ||=
      !saved || this.removed() || !!this.owner.context()?.editor;
    this.source.setDisabled(!this.editing || this.busy || this.interrupted || loading);
    for (const button of this.source.root.querySelectorAll('button')) {
      button.disabled =
        loading ||
        this.busy ||
        this.composing ||
        !this.editing ||
        this.interrupted ||
        (button.textContent === 'Add part contact' &&
          this.editing &&
          this.source.value().terminals.length >= 256);
    }
    this.results.controls(this.dirty || this.busy || this.composing, this.composing);
    this.tree.controls(this.busy || this.dirty || this.composing || loading);
    this.heading.textContent = this.editing
      ? this.base
        ? 'Edit manufacturer part'
        : 'New manufacturer part'
      : this.selected
        ? `${this.selected.manufacturer} · ${this.selected.order_code}`
        : 'Part declaration';
    this.status.textContent = this.dirty ? 'Unpublished changes' : this.removed() ? 'Removed' : '';
  }
}
