import { ManufacturerRecordFields } from './manufacturer-record-fields';
/** Informational series and embedded reference picture fields for one catalogue revision. */
import { element } from '../shared/controls/ui';
import { field } from '../shared/controls/form-fields';
import { ManufacturerPicture } from './manufacturer-picture';
import type { ManufacturerLibraryDetails } from '../bridge/manufacturer-library-types';
export class ManufacturerDetails {
  readonly identity = element('fieldset', 'settings-form catalogue-form');
  readonly record: ManufacturerRecordFields;
  private series = element('input', 'property-input');
  private picture: ManufacturerPicture;
  get root() {
    return this.picture.root;
  }
  get loading() {
    return this.picture.loading;
  }
  constructor(changed: () => void, report: (message: string) => void, settled: () => void) {
    this.picture = new ManufacturerPicture(changed, report, settled);
    this.identity.append(element('legend', '', 'Manufacturer and model'));
    field(this.identity, 'Series', this.series);
    this.record = new ManufacturerRecordFields(changed, report);
    this.identity.append(...this.record.identity.children);
    this.series.placeholder = 'Optional manufacturer product family';
    this.series.oninput = changed;
  }
  setKind(kind: string) {
    this.picture.setKind(kind);
  }
  bind(details: ManufacturerLibraryDetails | undefined, freshConnections = false) {
    this.series.value = details?.series ?? '';
    this.record.bind(details?.record, freshConnections);
    this.picture.bind(details?.picture ?? null);
  }
  value(): ManufacturerLibraryDetails {
    return {
      series: this.series.value,
      picture: this.picture.value(),
      record: this.record.value(),
    };
  }
  controls(locked: boolean, composing: boolean) {
    this.identity.disabled = locked;
    this.picture.controls(locked, composing);
    this.record.controls(locked || this.loading, composing);
    this.series.disabled = this.loading;
  }
  validationError() {
    return this.record.validationError();
  }
  loadSymbols() {
    this.record.loadSymbols();
  }
}
