/** Choose an exact MFP revision through the library's captured browsing controls. */
import { element } from '../shared/controls/ui';
import { ManufacturerPartPickerDialog } from './manufacturer-part-picker-dialog';
import {
  emptyManufacturerRecord,
  type ManufacturerLibraryData,
} from '../bridge/manufacturer-library-types';
import type { PartReview } from '../bridge/manufacturer-part-types';
export class PartPicker {
  readonly root = element('div', 'part-picker');
  readonly select = element('select', 'property-input');
  private browse = element('button', '', 'Browse MFP library…');
  private dialog: ManufacturerPartPickerDialog | null = null;
  private data: ManufacturerLibraryData | null = null;
  private locked = false;
  private generation = 0;
  constructor() {
    this.browse.type = 'button';
    this.browse.onclick = () => void this.choose();
    this.root.append(this.select, this.browse);
  }
  bind(rows: { id: string; label: string }[], selected = '', data?: ManufacturerLibraryData) {
    this.generation++;
    this.dialog?.cancel();
    this.data = data ?? null;
    this.select.replaceChildren(...rows.map((r) => new Option(r.label, r.id)));
    this.select.value = selected;
    this.controls(this.locked);
  }
  controls(disabled: boolean) {
    this.locked = disabled;
    this.select.disabled = disabled;
    this.browse.disabled = disabled || !this.data;
    if (disabled) this.dialog?.cancel();
  }
  private async choose() {
    if (this.locked || !this.data) return;
    const generation = this.generation;
    this.dialog ??= new ManufacturerPartPickerDialog();
    const key = await this.dialog.choose(this.data, this.select.value);
    if (
      key === null ||
      generation !== this.generation ||
      this.locked ||
      !this.select.querySelector(`option[value="${key}"]`)
    )
      return;
    if (this.select.value !== key) {
      this.select.value = key;
      this.select.dispatchEvent(new Event('change', { bubbles: true }));
    }
  }
}
/** Adapt captured review projections; browsing never re-queries or edits an external catalogue. */
export function reviewCatalogue(row: PartReview): ManufacturerLibraryData {
  const parts = row.parts.filter((p) => !!row.catalogue_records[p.key]);
  return {
    token: row.review,
    pending: false,
    mapping_pending: false,
    removed: [],
    parts,
    project_parts: row.parts.filter((p) => !row.catalogue_parts.includes(p.key)),
    numbers: row.catalogue_numbers ?? {},
    mappings: row.mappings ?? [],
    details: Object.fromEntries(
      row.parts.map((p) => [
        p.key,
        {
          series: row.catalogue_series?.[p.key] ?? '',
          picture: row.catalogue_pictures?.[p.key] ?? null,
          record: row.catalogue_records[p.key] ?? emptyManufacturerRecord(),
        },
      ]),
    ),
  };
}
