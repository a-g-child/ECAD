/** Small, visible exclusive choices using native radio focus and arrow-key behavior. */
import { element } from './ui';
let serial = 0;
export function segmentedChoice<T extends string>(
  label: string,
  options: readonly { value: T; label: string }[],
  changed: () => void = () => {},
) {
  const root = element('fieldset', 'segmented-choice');
  root.append(element('legend', 'visually-hidden', label));
  const name = `segmented-${++serial}`;
  const inputs = options.map((option, index) => {
    const item = element('label', 'segmented-option');
    const input = element('input');
    input.type = 'radio';
    input.name = name;
    input.value = option.value;
    input.checked = index === 0;
    input.addEventListener('change', changed);
    item.append(input, element('span', '', option.label));
    root.append(item);
    return input;
  });
  return {
    root,
    get value(): T {
      return inputs.find((input) => input.checked)!.value as T;
    },
    set value(value: T) {
      for (const input of inputs) input.checked = input.value === value;
    },
  };
}
