/** Literal multi-colour descriptions retain component boundaries without delimiter parsing. */
import { element } from './ui';
export function physicalColours(
  value: string | null,
  mixed: boolean,
  stage: (value: string) => void,
) {
  const values: string[] = value ? JSON.parse(value) : [];
  const placeholders = ['Base colour', 'Secondary (optional)', 'Third (optional)'];
  const root = element('div', 'control-stack');
  root.dataset.propertyComposite = 'physical-colours';
  root.title =
    'Changing a component replaces the complete colour description for every selected conductor.';
  const inputs = [0, 1, 2].map((index) => {
    const input = element('input', 'property-input');
    input.type = 'text';
    input.value = values[index] ?? '';
    input.setAttribute('aria-label', `Physical colour ${index + 1}`);
    input.placeholder = mixed ? 'Mixed' : placeholders[index];
    input.title =
      'Literal insulation description; Enter or Tab completes the edit and Escape reverts it';
    input.addEventListener('input', () => {
      inputs.forEach((field, i) => {
        field.placeholder = placeholders[i];
      });
      const next = inputs.map((field) => field.value);
      while (next.length && next.at(-1) === '') next.pop();
      stage(JSON.stringify(next));
    });
    root.append(input);
    return input;
  });
  return { root, first: inputs[0] };
}
