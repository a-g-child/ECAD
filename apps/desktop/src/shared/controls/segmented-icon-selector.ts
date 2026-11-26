import { element, tool } from './ui';
import type { IconName } from './icons';

/** A labelled exclusive choice. A mixed selection exposes each option's indeterminate state. */
export function segmentedIconSelector<T extends IconName>(
  label: string,
  choices: T[],
  selected: unknown,
  change: (value: T) => void,
) {
  const group = element('div', 'format-segments');
  group.setAttribute('role', 'group');
  group.setAttribute('aria-label', label);
  for (const value of choices) {
    const button = tool(label + ': ' + value, value, () => {
      for (const item of group.querySelectorAll('button'))
        item.setAttribute('aria-pressed', String(item === button));
      change(value);
    });
    button.setAttribute(
      'aria-pressed',
      selected === 'mixed' ? 'mixed' : String(selected === value),
    );
    group.append(button);
  }
  return group;
}
