/** Unit changes are staged until Apply, preserving invalid or exact pending editor values. */
import { element } from '../shared/controls/ui';
import { segmentedChoice } from '../shared/controls/segmented-choice';
import {
  lengthUnit,
  lengthUnitIssue,
  setLengthUnit,
  type LengthUnit,
} from '../shared/controls/dimensions';
import { preferenceField } from './preference-page';

export class UnitsPage {
  readonly id = 'units';
  readonly label = 'Measurement units';
  readonly description = 'Display lengths in your preferred units.';
  readonly icon = 'ruler' as const;
  readonly keywords =
    'measurement length millimetres millimeters inches micrometres micrometers mm in um µm';
  readonly root = element('div', 'settings-form');
  private dirty = false;
  private resetPending = false;
  private choice = segmentedChoice<LengthUnit>(
    'Measurement units',
    [
      { value: 'mm', label: 'mm' },
      { value: 'in', label: 'in' },
      { value: 'um', label: 'µm' },
    ],
    () => {
      this.dirty = true;
    },
  );
  constructor() {
    this.root.append(
      preferenceField('Length units', this.choice.root, this.keywords),
      element(
        'p',
        'settings-note',
        'Millimetres (mm), decimal inches (in), or micrometres (µm). Changes apply when you choose Apply or OK. Exact document values stay unchanged; invalid unfinished lengths must be corrected first.',
      ),
    );
  }
  get issue() {
    return this.resetPending
      ? 'Reset is pending. Apply replaces saved measurement units.'
      : lengthUnitIssue();
  }
  load() {
    this.choice.value = lengthUnit();
    this.dirty = this.resetPending = false;
  }
  reset() {
    this.choice.value = 'mm';
    this.dirty = this.resetPending = true;
  }
  apply() {
    if (this.dirty && (this.resetPending || this.choice.value !== lengthUnit()))
      setLengthUnit(this.choice.value, this.resetPending);
  }
}
