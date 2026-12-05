/** Schema controls edit semantic fields independently of cells and project values. */
import type { SheetField } from '../../bridge/types';
import { element } from '../../shared/controls/ui';
import { textEditor } from '../../text';
export class TemplateFields {
  readonly root = element('div', 'settings-form');
  readonly fields: SheetField[];
  constructor(
    fields: SheetField[],
    private changed: () => void,
  ) {
    this.fields = structuredClone(fields);
    this.render();
  }
  private render() {
    this.root.replaceChildren();
    this.fields.forEach((field, index) => {
      const group = element('fieldset');
      group.dataset.propertyComposite = '';
      group.append(element('legend', '', `Sheet field ${index + 1}`));
      const add = (name: string, control: HTMLElement) => {
        control.setAttribute('aria-label', `${name} ${index + 1}`);
        const label = element('label', 'settings-field');
        label.append(element('span', '', name), control);
        group.append(label);
      };
      const name = textEditor('property-input property-text', 2);
      name.value = field.label;
      name.addEventListener('input', () => {
        field.label = name.value;
        this.changed();
      });
      add('Field label', name);
      const type = element('select', 'property-input');
      for (const kind of ['text', 'integer', 'boolean']) {
        const o = element('option', '', kind);
        o.value = kind;
        type.append(o);
      }
      type.value = field.kind;
      type.addEventListener('change', () => {
        field.kind = type.value as SheetField['kind'];
        this.changed();
      });
      add('Field type', type);
      const hasDefault = element('input');
      hasDefault.type = 'checkbox';
      hasDefault.checked = field.default !== null;
      const value = textEditor('property-input property-text', 2);
      value.value = field.default ?? '';
      value.readOnly = !hasDefault.checked;
      hasDefault.addEventListener('change', () => {
        value.readOnly = !hasDefault.checked;
        field.default = hasDefault.checked ? value.value : null;
        this.changed();
      });
      value.addEventListener('input', () => {
        field.default = value.value;
        this.changed();
      });
      add('Use field default', hasDefault);
      add('Field default', value);
      const required = element('input');
      required.type = 'checkbox';
      required.checked = field.required;
      required.addEventListener('change', () => {
        field.required = required.checked;
        this.changed();
      });
      add('Required field', required);
      const remove = element('button', 'plain', `Remove field ${index + 1}`);
      remove.type = 'button';
      remove.addEventListener('click', () => {
        this.fields.splice(index, 1);
        this.render();
        this.changed();
      });
      group.append(remove);
      this.root.append(group);
    });
    const addField = (name: string, fieldLabel: string) => {
      const button = element('button', 'plain', name);
      button.type = 'button';
      button.addEventListener('click', () => {
        this.fields.push({
          id: null,
          label: fieldLabel,
          kind: 'text',
          default: null,
          required: false,
        });
        this.render();
        this.changed();
      });
      return button;
    };
    const presets = element('details');
    presets.append(element('summary', '', 'Common drawing fields'));
    for (const title of [
      'Drawing date',
      'Drawn by',
      'Checked by',
      'Check date',
      'Approved by',
      'Approval date',
      'Drawing status',
      'Scale',
    ])
      presets.append(addField(title, title));
    this.root.append(
      addField('Add custom text field', 'New field'),
      presets,
      element(
        'p',
        'settings-note',
        'Apply the field, then choose it under Insert variable → Sheet entries. Enter its value in Sheets and paper on each drawing.',
      ),
    );
  }
}
