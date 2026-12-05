/** Reference-only mapping intent shared by reusable symbols and placed occurrences. */
import { element } from './ui';
import { field } from './form-fields';
import { ConnectionMappingGraph, type MappingEndpoint } from './connection-mapping-graph';
import type { SymbolBody } from '../../bridge/types';
export type MappingMode = 'automatic' | 'custom' | 'selection';
export interface ReferenceMappingValue {
  mode: MappingMode;
  links: { pin: string; connection: string }[];
}
export class ReferenceMapping {
  readonly root = element('section', 'reference-mapping');
  private select = element('select', 'property-input');
  private status = element('p', 'settings-note');
  private body: SymbolBody | null = null;
  private endpoints: MappingEndpoint[] = [];
  private custom = new Map<string, string>();
  private links = new Map<string, string>();
  private graph = new ConnectionMappingGraph((pin, connection) => {
    if (connection) {
      for (const [other, target] of this.custom)
        if (target === connection) this.custom.delete(other);
      this.custom.set(pin, connection);
    } else this.custom.delete(pin);
    this.links = new Map(this.custom);
    this.paint();
    this.changed();
  });
  constructor(private changed: () => void) {
    this.select.append(new Option('Automatic', 'automatic'), new Option('Custom', 'custom'));
    field(this.root, 'Mapping', this.select);
    this.select.setAttribute('aria-label', 'Mapping mode');
    this.root.append(this.status, this.graph.root);
    this.select.onchange = () => {
      this.links = this.select.value === 'automatic' ? this.automatic() : new Map(this.custom);
      this.paint();
      this.changed();
    };
  }
  bind(
    body: SymbolBody | null,
    endpoints: MappingEndpoint[],
    saved?: Partial<ReferenceMappingValue>,
  ) {
    this.body = body;
    this.endpoints = endpoints;
    this.select.value = saved ? (saved.mode ?? 'custom') : 'automatic';
    this.links = saved ? new Map(saved.links?.map((l) => [l.pin, l.connection])) : this.automatic();
    this.custom = new Map(this.links);
    this.paint();
  }
  private automatic() {
    const links = new Map<string, string>();
    for (const pin of this.body?.pins ?? []) {
      const matches = this.endpoints.filter((e) => e.label === pin.label);
      if (matches.length === 1 && this.body!.pins.filter((p) => p.label === pin.label).length === 1)
        links.set(pin.id, matches[0].id);
    }
    return links;
  }
  get complete() {
    if (this.body?.connector_contacts) return true;
    return (
      !!this.body?.pins.length &&
      this.links.size === this.body.pins.length &&
      new Set(this.links.values()).size === this.links.size &&
      [...this.links].every(
        ([pin, connection]) =>
          this.body!.pins.some((p) => p.id === pin) &&
          this.endpoints.some((e) => e.id === connection),
      )
    );
  }
  value(): ReferenceMappingValue {
    if (this.body?.connector_contacts) return { mode: 'selection', links: [] };
    return {
      mode: this.select.value as MappingMode,
      links: [...this.links].map(([pin, connection]) => ({ pin, connection })),
    };
  }
  controls(disabled: boolean) {
    this.select.disabled = disabled;
    this.graph.controls(disabled);
  }
  private paint() {
    this.graph.root.hidden = this.select.value !== 'custom';
    this.graph.bind(this.body, this.endpoints, this.links, null, { showPreviews: false });
    const count = this.body?.pins.length ?? 0;
    this.status.textContent = `${this.links.size} of ${count} reference pins mapped${count && !this.complete ? ' · Use Custom to connect unmatched pins' : ''}`;
  }
}
