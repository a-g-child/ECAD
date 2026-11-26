/** Three implemented workspace pages share presentation, not document-edit authority. */
import { element } from '../shared/controls/ui';
import type { IconName } from '../shared/controls/icons';

export interface PreferencePage {
  id: string;
  label: string;
  description: string;
  icon: IconName;
  root: HTMLElement;
  keywords: string;
  issue: string;
  load(): void;
  reset(): void;
  apply(): void;
}
export function preferenceField(label: string, control: HTMLElement, keywords: string) {
  const row = element('div', 'settings-field preference-setting');
  row.dataset.preferenceKeywords = `${label} ${keywords}`;
  row.append(element('span', '', label), control);
  return row;
}
