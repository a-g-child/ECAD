import { element } from './ui';
const fontNames = [
  'Arial',
  'Calibri',
  'Helvetica',
  'Verdana',
  'Times New Roman',
  'Georgia',
  'Courier New',
  'sans-serif',
  'serif',
  'monospace',
];
export function fontFamilySelector(family: HTMLTextAreaElement, inheritable: boolean) {
  family.title += '\nChoose a font family or type its name. Availability depends on this computer.';
  const familyControl = element('div', 'font-family-control appearance-control');
  const choices = element('select', 'property-input font-family-choices');
  choices.setAttribute('aria-label', `${family.getAttribute('aria-label')} choices`);
  choices.title = 'Choose font family';
  const custom = element('option', '', 'Custom');
  custom.value = '';
  choices.append(custom);
  if (inheritable) {
    const option = element('option', '', 'Default');
    option.value = '@default';
    choices.append(option);
  }
  for (const name of fontNames) {
    const option = element('option', '', name);
    option.value = name;
    option.style.fontFamily = name;
    choices.append(option);
  }
  const sync = () => {
    choices.value = fontNames.includes(family.value) ? family.value : '';
  };
  family.addEventListener('input', () => {
    sync();
    const query = family.value.trim().toLowerCase();
    const term =
      !choices.value && fontNames.some((name) => name.toLowerCase().includes(query)) ? query : '';
    for (const option of choices.options)
      option.hidden =
        fontNames.includes(option.value) && !option.value.toLowerCase().includes(term);
  });
  choices.addEventListener('change', () => {
    if (!choices.value) return;
    family.value = choices.value === '@default' ? '' : choices.value;
    family.dispatchEvent(new Event('input', { bubbles: true }));
  });
  sync();
  const menu = element('span', 'font-family-menu');
  const arrow = element('span', '', '⌄');
  arrow.setAttribute('aria-hidden', 'true');
  menu.append(choices, arrow);
  familyControl.append(family, menu);
  return familyControl;
}
