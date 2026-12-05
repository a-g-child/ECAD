import type { SheetField } from '../../bridge/types';
/** Grouped variable selection returns a typed field key; it never resolves project values. */
import { element } from '../controls/ui';
const groups: [string, [string, string][]][] = [
  [
    'Company',
    [
      ['company.name', 'Name'],
      ['company.address', 'Address'],
    ],
  ],
  ['Engineer', [['engineer.name', 'Name']]],
  [
    'Project',
    [
      ['project.title', 'Title'],
      ['project.product', 'Product'],
      ['project.client', 'Client'],
      ['project.contract', 'Contract'],
      ['project.issue', 'Issue'],
      ['project.issue_date', 'Issue date'],
    ],
  ],
  [
    'Document',
    [
      ['document.title', 'Title'],
      ['document.number', 'Number'],
      ['document.revision', 'Revision'],
      ['document.sheet_count', 'Sheet count'],
    ],
  ],
  [
    'Sheet',
    [
      ['sheet.title', 'Title'],
      ['sheet.number', 'Number'],
    ],
  ],
];
export class TemplateVariablePicker {
  readonly labels = new Map<string, string>();
  readonly dialog = element('dialog', 'variable-picker');
  private complete: ((key: string | null) => void) | null = null;
  constructor(customFields: SheetField[] = []) {
    this.dialog.setAttribute('aria-label', 'Insert variable');
    const heading = element('strong', '', 'Insert variable');
    const tree = element('div', 'variable-tree');
    tree.setAttribute('aria-label', 'Template variables');
    const entries: [string, string][] = customFields
      .filter((field) => field.id)
      .map((field) => [`sheet.entry:${field.id}`, field.label]);
    const sections: typeof groups = [...groups, ['Sheet entries', entries]];
    for (const [group, fields] of sections) {
      const branch = element('details');
      branch.open = true;
      branch.append(element('summary', '', group));
      if (!fields.length)
        branch.append(
          element(
            'p',
            'settings-note',
            'Add a named text field in template properties under Sheet fields, then apply it to make it available here.',
          ),
        );
      for (const [key, label] of fields) {
        this.labels.set(key, group === 'Sheet entries' ? label : key);
        const leaf = element('button', 'variable-leaf', label);
        leaf.type = 'button';
        const accessibleName = group === 'Sheet entries' ? `Sheet entry ${label}` : key;
        leaf.title = accessibleName;
        leaf.setAttribute('aria-label', accessibleName);
        leaf.addEventListener('click', () => this.finish(key));
        branch.append(leaf);
      }
      tree.append(branch);
    }
    const cancel = element('button', 'plain', 'Cancel variable insertion');
    cancel.type = 'button';
    cancel.addEventListener('click', () => this.finish(null));
    this.dialog.append(heading, tree, cancel);
    this.dialog.addEventListener('cancel', (e) => {
      e.preventDefault();
      e.stopPropagation();
      this.finish(null);
    });
    // Picker keys must never complete fields or cancel an enclosing placement tool.
    this.dialog.addEventListener('keydown', (e) => e.stopPropagation());
  }
  open(complete: (key: string | null) => void) {
    if (this.dialog.open) return;
    this.complete = complete;
    this.dialog.showModal();
    this.dialog.querySelector('summary')?.focus();
  }
  private finish(key: string | null) {
    const complete = this.complete;
    this.complete = null;
    this.dialog.close();
    complete?.(key);
  }
}
