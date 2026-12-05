/** Part identification, sourcing, connection references and representation links. */
import { element } from '../shared/controls/ui';
import { field } from '../shared/controls/form-fields';
import { propertySection } from '../shared/controls/property-sections';
import { ManufacturerRows } from './manufacturer-record-rows';
import { ManufacturerConnections } from './manufacturer-connections';
import { ManufacturerDefaultSymbolField } from './manufacturer-default-symbol';
import {
  emptyManufacturerRecord,
  type ManufacturerCatalogueRecord,
  type ManufacturerResource,
  type ManufacturerSupplier,
  type ManufacturerAssetLink,
} from '../bridge/manufacturer-library-types';
export class ManufacturerRecordFields {
  readonly root = element('fieldset', 'settings-form catalogue-form');
  readonly identity = element('div', 'settings-form');
  private model = element('input', 'property-input');
  private internal = element('input', 'property-input');
  private notes = element('textarea', 'property-input');
  private datasheets: ManufacturerRows<ManufacturerResource>;
  private suppliers: ManufacturerRows<ManufacturerSupplier>;
  private links: ManufacturerRows<ManufacturerAssetLink>;
  private connections: ManufacturerConnections;
  private symbol: ManufacturerDefaultSymbolField;
  constructor(changed: () => void, report: (message: string) => void) {
    this.root.append(element('legend', '', 'Part information'));
    field(this.identity, 'Model', this.model);
    this.model.oninput = changed;
    const internal = propertySection('Internal identification', true);
    field(internal, 'Internal part number', this.internal);
    field(internal, 'Internal part details', this.notes);
    this.internal.oninput = this.notes.oninput = changed;
    const sourcing = propertySection('Datasheets and suppliers', true);
    this.datasheets = new ManufacturerRows(
      'Datasheet',
      [
        { key: 'label', label: 'label' },
        { key: 'location', label: 'link' },
      ],
      () => ({ label: 'Datasheet', location: '' }),
      changed,
    );
    this.suppliers = new ManufacturerRows(
      'Supplier',
      [
        { key: 'name', label: 'name' },
        { key: 'part_number', label: 'part number' },
        { key: 'location', label: 'link' },
        { key: 'details', label: 'details', multiline: true },
      ],
      () => ({ name: '', part_number: '', location: '', details: '' }),
      changed,
    );
    sourcing.append(this.datasheets.root, this.suppliers.root);
    this.connections = new ManufacturerConnections(changed);
    const resources = propertySection('Symbols, 2D drawings and 3D models', true);
    this.symbol = new ManufacturerDefaultSymbolField(changed, report);
    this.links = new ManufacturerRows<ManufacturerAssetLink>(
      'Representation',
      [
        {
          key: 'kind',
          label: 'kind',
          choices: [
            ['symbol', 'Symbol'],
            ['drawing_2d', '2D CAD drawing'],
            ['model_3d', '3D model'],
          ],
        },
        { key: 'label', label: 'label' },
        { key: 'location', label: 'link' },
      ],
      () => ({ kind: 'drawing_2d', label: '', location: '' }),
      changed,
    );
    resources.append(
      this.symbol.root,
      element(
        'p',
        'settings-note',
        '2D drawing and 3D model links are fixed part references, independent of sheet symbols. Files are not imported or placed when a link is saved.',
      ),
      this.links.root,
    );
    this.root.append(internal, sourcing, this.connections.root, resources);
  }
  bind(value: ManufacturerCatalogueRecord | undefined, fresh = false) {
    const v = value ?? emptyManufacturerRecord();
    this.model.value = v.model;
    this.internal.value = v.internal_part_number;
    this.notes.value = v.internal_details;
    this.datasheets.bind(v.datasheets);
    this.suppliers.bind(v.suppliers);
    this.connections.bind(v.connections, fresh);
    this.links.bind(v.links);
    this.symbol.bind(v.default_symbol);
  }
  value(): ManufacturerCatalogueRecord {
    return {
      model: this.model.value,
      internal_part_number: this.internal.value,
      internal_details: this.notes.value,
      datasheets: this.datasheets.value(),
      suppliers: this.suppliers.value(),
      connections: this.connections.value(),
      links: this.links.value(),
      default_symbol: this.symbol.value(),
    };
  }
  validationError() {
    return this.connections.validationError();
  }
  loadSymbols() {
    void this.symbol.load();
  }
  controls(locked: boolean, composing: boolean) {
    this.root.disabled = locked;
    this.model.disabled = locked;
    for (const b of this.root.querySelectorAll('button')) b.disabled = composing;
  }
}
