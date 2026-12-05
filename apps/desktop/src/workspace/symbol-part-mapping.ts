import { PartPicker } from './manufacturer-part-picker';
/** Separate structural mapping editor; publication changes library recommendations, never existing sheets. */
import { invoke } from '@tauri-apps/api/core';
import { element, closeButton } from '../shared/controls/ui';
import { field } from '../shared/controls/form-fields';
import { send, inputId, errorText, native, nativeClient } from '../bridge/transport';
import type { Context, SymbolBody } from '../bridge/types';
import type { ManufacturerLibraryData } from '../bridge/manufacturer-library-types';
import type { ManufacturerPart } from '../bridge/manufacturer-part-types';
import { ReferenceMapping } from '../shared/controls/reference-mapping';
import type { MappingEndpoint } from '../shared/controls/connection-mapping-graph';
export class SymbolPartMappingEditor {
  readonly root = element('section', 'part-mapping-editor');
  private symbol = element('select', 'property-input');
  private fixed = element('p', 'mapping-fixed-target');
  private fixedSymbol = false;
  private picker = new PartPicker();
  private part = this.picker.select;
  private status = element('p', 'settings-note');
  private error = element('p', 'settings-error');
  private save = element('button', '', 'Apply part mapping');
  private revert = element('button', '', 'Cancel');
  private mapping = new ReferenceMapping(() => this.edit());
  private catalogue: ManufacturerLibraryData | null = null;
  private bodies: SymbolBody[] = [];
  private interrupted = false;
  private dirty = false;
  private busy = false;
  private pending: Promise<unknown> = Promise.resolve();
  private loaded = false;
  private ready = false;
  constructor(private owner: { context: () => Context | null; close: () => Promise<void> | void }) {
    this.root.setAttribute('aria-label', 'Symbol manufacturer mapping');
    const header = element('div', 'pane-header');
    const close = closeButton('Close symbol manufacturer mapping');
    close.onclick = () => void this.close();
    header.append(element('strong', '', 'Assign manufacturer part'), close);
    const sources = element('div', 'part-mapping-sources');
    const target = element('div');
    target.append(this.symbol, this.fixed);
    field(sources, 'Symbol', target);
    field(sources, 'Manufacturer part', this.picker.root);
    this.picker.root.removeAttribute('aria-label');
    this.symbol.setAttribute('aria-label', 'Mapping symbol');
    this.part.setAttribute('aria-label', 'Mapping manufacturer part');
    this.symbol.onchange = () => this.bindPair('symbol');
    this.part.onchange = () => this.bindPair('part');
    const actions = element('div', 'symbol-action-row');
    actions.append(this.save, this.revert);
    this.save.onclick = () => void this.publish();
    this.revert.onclick = () => void this.cancel();
    this.error.setAttribute('role', 'alert');
    this.root.append(header, sources, this.mapping.root, actions, this.status, this.error);
  }

  updateContext() {
    this.controls();
  }
  get pendingFields() {
    return this.dirty || this.busy;
  }
  async load(symbol?: string | null, part?: string | null) {
    if (this.dirty || this.busy) return;
    this.busy = true;
    this.ready = false;
    this.status.textContent = this.error.textContent = '';
    this.fixedSymbol = !!symbol;
    this.symbol.hidden = this.fixedSymbol;
    this.fixed.hidden = !this.fixedSymbol;
    this.fixed.textContent = this.bodies.find((b) => b.key === symbol)?.name ?? 'Loading symbol…';
    this.controls();
    try {
      const mfp = await send({ type: 'manufacturer_library', request: { operation: 'query' } });
      const symbols = await send({ type: 'symbol_library', request: { operation: 'query' } });
      if (!mfp.manufacturer_library || !symbols.symbol_library)
        throw new Error('Library sources are unavailable');
      this.catalogue = mfp.manufacturer_library;
      this.bodies = [
        ...new Map(
          symbols.symbol_library.revisions
            .filter((r) => !r.removed)
            .map((r) => [r.body.key, r.body]),
        ).values(),
      ];
      this.symbol.replaceChildren(new Option('Choose a symbol revision', ''));
      for (const body of this.bodies)
        this.symbol.append(
          new Option(
            body.name + ' · ' + this.revisionLabel(body.key, symbols.symbol_library.revisions),
            body.key,
          ),
        );
      this.picker.bind(
        [
          { id: '', label: 'Choose a manufacturer part revision' },
          ...this.catalogue.parts
            .filter((p) => !this.catalogue!.removed.includes(p.key.split(':')[0]))
            .map((p) => ({
              id: p.key,
              label: `${p.manufacturer} ${p.order_code} · Revision ${this.catalogue!.numbers[p.key] ?? '?'}`,
            })),
        ],
        part ?? '',
        this.catalogue,
      );
      this.symbol.value = symbol ?? '';
      this.part.value = part ?? '';
      if (!this.loaded && this.catalogue.mapping_pending) {
        this.interrupted = this.dirty = true;
        this.showError(
          'Unfinished mapping fields were interrupted by a window reload. Cancel and reopen to continue.',
        );
      }
      this.loaded = true;
      this.bindPair(symbol ? 'symbol' : 'part');
      this.ready = true;
    } catch (e) {
      this.showError(errorText(e));
    } finally {
      this.busy = false;
      this.controls();
    }
  }
  private revisionLabel(key: string, rows: { body: SymbolBody; number: string | null }[]) {
    return `Revision ${rows.find((r) => r.body.key === key)?.number ?? 'saved'}`;
  }
  private bindPair(changed: 'symbol' | 'part') {
    this.status.textContent = '';
    const maps = this.catalogue?.mappings ?? [];
    if (changed === 'symbol' && this.symbol.value && !this.part.value)
      this.part.value =
        maps.find((m) => m.symbol === this.symbol.value && m.symbol_default)?.part ?? '';
    if (changed === 'part' && this.part.value && !this.symbol.value) {
      const record = this.catalogue?.details[this.part.value]?.record.default_symbol;
      this.symbol.value =
        maps.find((m) => m.part === this.part.value && m.part_default)?.symbol ??
        (record ? `${record.definition}:${record.revision}` : '');
    }
    const map = maps.find(
      (m) => m.symbol === this.symbol.value && m.part === this.part.value && m.current,
    );
    this.fixed.textContent = this.symbol.selectedOptions[0]?.textContent ?? 'Choose a symbol';
    this.mapping.bind(this.body(), this.endpoints(), map);
    this.mapping.root.hidden =
      !!this.body()?.connector_contacts || !this.body() || !this.selectedPart();
    this.controls();
  }
  private body() {
    return this.bodies.find((b) => b.key === this.symbol.value) ?? null;
  }
  private selectedPart(): ManufacturerPart | undefined {
    return this.catalogue?.parts.find((p) => p.key === this.part.value);
  }
  private endpoints(): MappingEndpoint[] {
    const part = this.selectedPart();
    if (!part) return [];
    return part.terminals.length
      ? part.terminals.map((t) => ({ id: `terminal:${t.id}`, label: t.designation }))
      : (this.catalogue?.details[part.key]?.record.connections ?? []).map((c) => ({
          id: `catalogue:${c.id}`,
          label: c.reference,
          detail: c.details,
        }));
  }
  private edit() {
    if (this.busy || !this.loaded) return;
    this.dirty = true;
    this.status.textContent = 'Unsaved mapping';
    this.error.textContent = '';
    this.pending = this.pending
      .catch(() => undefined)
      .then(() =>
        send({
          type: 'manufacturer_library',
          request: { operation: 'mapping_pending', pending: true, input: inputId() },
        }),
      )
      .catch((e) => {
        this.showError(errorText(e));
        throw e;
      });
    this.controls();
  }
  private controls() {
    this.symbol.disabled = this.busy || this.dirty || !this.ready;
    this.picker.controls(this.busy || this.dirty || !this.ready);
    this.mapping.controls(this.busy || this.interrupted || !this.ready);
    this.save.disabled =
      this.busy ||
      this.interrupted ||
      !this.ready ||
      !this.mapping.complete ||
      !this.owner.context();
    this.revert.disabled = this.busy;
  }
  private async cancel() {
    await this.reset();
    if (!this.dirty && !this.busy) await this.owner.close();
  }
  async reset() {
    if (this.busy) return;
    try {
      await this.pending;
      await send({
        type: 'manufacturer_library',
        request: { operation: 'mapping_pending', pending: false, input: inputId() },
      });
      this.dirty = this.interrupted = false;
      this.error.textContent = '';
      this.bindPair('symbol');
    } catch (e) {
      this.showError(errorText(e));
    }
  }
  private async publish() {
    const context = this.owner.context();
    if (!context || !this.catalogue || this.save.disabled) return;
    this.busy = true;
    this.controls();
    try {
      await this.pending;
      const reply = await send({
        type: 'manufacturer_library',
        request: {
          operation: 'mutate',
          context,
          action: 'library.manufacturer_parts.save_mapping',
          expected: this.catalogue.token,
          input: inputId(),
          values: {
            kind: 'mapping',
            map: {
              symbol: this.symbol.value,
              part: this.part.value,
              ...this.mapping.value(),
              symbol_default:
                this.catalogue.mappings.some(
                  (m) =>
                    m.symbol === this.symbol.value &&
                    m.part === this.part.value &&
                    m.symbol_default,
                ) ||
                !this.catalogue.mappings.some((m) => m.symbol === this.symbol.value && m.current),
              part_default:
                this.catalogue.mappings.some(
                  (m) =>
                    m.symbol === this.symbol.value && m.part === this.part.value && m.part_default,
                ) || !this.catalogue.mappings.some((m) => m.part === this.part.value && m.current),
            },
          },
        },
      });
      if (!reply.manufacturer_library) throw new Error('Saved mapping response is missing');
      this.catalogue = reply.manufacturer_library;
      this.dirty = false;
      this.error.textContent = '';
      this.bindPair('symbol');
      this.status.textContent = 'Mapping saved';
    } catch (e) {
      this.showError(errorText(e));
    } finally {
      this.busy = false;
      this.controls();
    }
  }
  showError(message: string) {
    this.error.textContent = message;
  }
  private async close() {
    if (this.dirty || this.busy) {
      this.showError('Apply or cancel the mapping before closing');
      return;
    }
    await this.owner.close();
  }
}
let browserContext: () => Context | null = () => null;
let browser: SymbolPartMappingEditor | null = null;
let dialog: HTMLDialogElement | null = null;
export async function openSymbolPartMapping(
  context: () => Context | null,
  symbol?: string,
  part?: string,
) {
  if (native) {
    await invoke('open_symbol_part_mapping', {
      source: { symbol: symbol ?? null, part: part ?? null },
      client: await nativeClient(),
    });
    return;
  }
  browserContext = context;
  if (!dialog) {
    dialog = element('dialog', 'part-mapping-dialog');
    browser = new SymbolPartMappingEditor({
      context: () => browserContext(),
      close: () => dialog!.close(),
    });
    dialog.append(browser.root);
    document.body.append(dialog);
    dialog.addEventListener('cancel', (e) => {
      if (browser?.pendingFields) e.preventDefault();
    });
  }
  if (!dialog.open) dialog.showModal();
  await browser!.load(symbol, part);
}
