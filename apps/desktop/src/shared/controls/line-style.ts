/** Shared portable line-pattern choices for each editor's existing property transaction. */
import type { LinePattern } from '../../bridge/types';
import { element } from './ui';
export function lineStyle(
  value: LinePattern | undefined,
  changed: (value: LinePattern) => void,
  useDefault?: () => void,
) {
  const select = element('select', 'property-input');
  select.setAttribute('aria-label', 'Line style');
  for (const [key, label] of [
    ['solid', 'Solid'],
    ['dashed', 'Dashed'],
    ['dotted', 'Dotted'],
    ['dash_dot', 'Dash-dot'],
  ]) {
    const option = element('option', '', label);
    option.value = key;
    select.append(option);
  }
  if (useDefault) {
    const option = element('option', '', 'Use default');
    option.value = '__inherit';
    select.append(option);
  }
  select.value = value ?? (useDefault ? '__inherit' : 'solid');
  select.addEventListener('change', () => {
    if (select.value === '__inherit') useDefault?.();
    else changed(select.value as LinePattern);
  });
  return select;
}
