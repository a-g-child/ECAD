/** Editable per-revision sections for user-labelled literal fields. */
import { propertySection } from '../../shared/controls/property-sections';
import { commandButton, element } from '../../shared/controls/ui';
import type { CableProperty, CableGroup } from '../../bridge/cable-library-types';
interface Group {
  root: HTMLDetailsElement;
  name: HTMLInputElement;
  rows: HTMLElement;
}
interface Row {
  root: HTMLElement;
  group: Group;
  key: HTMLInputElement;
  text: HTMLInputElement;
  move: HTMLSelectElement;
}
export class CablePropertyGroups {
  readonly root = propertySection('Custom properties', true);
  private groups: Group[] = [];
  private rows: Row[] = [];
  private general: Group;
  constructor(private changed: () => void) {
    const add = commandButton('Add property category', 'folder');
    add.onclick = () => {
      const group = this.makeGroup('');
      group.name.focus();
      changed();
    };
    this.root.append(add);
    this.general = this.makeGroup('', true);
  }
  private makeGroup(name: string, general = false) {
    const root = general ? this.root : propertySection(name || 'New property category', true);
    const input = element('input', 'property-input');
    input.value = name;
    input.setAttribute('aria-label', 'Property category name');
    const group = { root, name: input, rows: element('div') };
    if (!general) {
      this.groups.push(group);
      this.root.append(root);
      input.oninput = () => {
        root.querySelector('summary')!.textContent = input.value || 'New property category';
        this.refresh();
        this.changed();
      };
      const remove = commandButton('Remove empty category', 'delete');
      remove.onclick = () => {
        if (group.rows.childElementCount) return;
        this.groups = this.groups.filter((g) => g !== group);
        root.remove();
        this.refresh();
        this.changed();
      };
      root.append(input, remove);
    }
    const add = commandButton(general ? 'Add property' : 'Add property to category', 'add');
    add.onclick = () => {
      const row = this.add(group, { label: '', value: '' });
      row.key.focus();
      this.changed();
    };
    root.append(group.rows, add);
    this.refresh();
    return group;
  }
  private add(group: Group, property: CableProperty) {
    const key = element('input', 'property-input'),
      text = element('input', 'property-input'),
      move = element('select', 'property-input');
    const row = { root: element('div', 'cable-property-row'), group, key, text, move };
    key.value = property.label;
    text.value = property.value;
    key.placeholder = 'Property label';
    text.placeholder = 'Value';
    key.oninput = text.oninput = this.changed;
    move.onchange = () => {
      row.group = [this.general, ...this.groups][move.selectedIndex];
      row.group.rows.append(row.root);
      this.refresh();
      this.changed();
    };
    const remove = commandButton('Remove property', 'delete', '');
    remove.onclick = () => {
      this.rows = this.rows.filter((r) => r !== row);
      row.root.remove();
      this.refresh();
      this.changed();
    };
    row.root.append(key, text, move, remove);
    group.rows.append(row.root);
    this.rows.push(row);
    this.refresh();
    return row;
  }
  private refresh() {
    for (const [i, row] of this.rows.entries()) {
      row.key.setAttribute('aria-label', `Property ${i + 1} label`);
      row.text.setAttribute('aria-label', `Property ${i + 1} value`);
      row.move.setAttribute('aria-label', `Property ${i + 1} category`);
      row.move.replaceChildren(
        ...[
          'Uncategorised',
          ...this.groups.map((g) => g.name.value || 'New property category'),
        ].map((n) => element('option', '', n)),
      );
      row.move.selectedIndex = [this.general, ...this.groups].indexOf(row.group);
      row.move.hidden = !this.groups.length;
    }
    for (const g of this.groups) {
      const b = g.root.querySelector('button')!;
      b.hidden = !!g.rows.childElementCount;
    }
  }
  bind(properties: CableProperty[], groups: CableGroup[]) {
    this.rows = [];
    for (const g of this.groups) g.root.remove();
    this.groups = [];
    this.general.rows.replaceChildren();
    for (const p of properties) this.add(this.general, p);
    for (const g of groups) {
      const group = this.makeGroup(g.name);
      for (const p of g.properties) this.add(group, p);
    }
  }
  value() {
    const fields = (g: Group) =>
      this.rows
        .filter((r) => r.group === g)
        .map((r) => ({ label: r.key.value, value: r.text.value }));
    return {
      properties: fields(this.general),
      groups: this.groups.map((g) => ({ name: g.name.value.trim(), properties: fields(g) })),
    };
  }
}
