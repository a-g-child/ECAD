import type { PropertyRow } from '../../bridge/types';
import { element } from '../../shared/controls/ui';
import { lengthSpinBox } from '../../shared/controls/numeric-spin-box';
import { readDimension } from '../../shared/controls/dimensions';

/** The bridge edits a point atomically. Preserve the untouched component's exact integer. */
export function textPosition(row: PropertyRow, stage: (key: string, value: string) => void) {
  const root = element('div', 'text-position');
  root.dataset.property = row.key;
  root.dataset.propertyComposite = '';
  const original = row.axes ?? row.value?.split(',').map((v) => v.trim()) ?? [];
  ['X', 'Y'].forEach((axis, index) => {
    const input = element('input', 'property-input');
    input.value = original[index] ?? '';
    input.placeholder = original[index] == null ? 'Mixed' : '';
    const line = element('div', 'property-row');
    const label = element('label', 'property-label', axis);
    input.id = 'text-position-' + axis;
    label.htmlFor = input.id;
    line.append(label, lengthSpinBox(input, axis + ' (µm)', { step: 100n, precision: 3 }));
    root.append(line);
    input.addEventListener('input', () =>
      stage('text_anchor_' + axis.toLowerCase(), readDimension(input)),
    );
  });

  return root;
}
