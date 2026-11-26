/** Complete source pairing and screen-layer coverage, referring only to explicit part-local cores. */
import { element } from '../../shared/controls/ui';
import { field, options } from '../../shared/controls/form-fields';
import type { CableSourceConstruction, CableSourceCore } from '../../bridge/cable-part-types';
export class CablePartConstruction {
  readonly root = element('fieldset', 'settings-form');
  private declared = element('input');
  private groups = element('div', 'settings-form');
  private addPair = element('button', 'plain', 'Add declared pair');
  private addScreen = element('button', 'plain', 'Add declared screen');
  private cores: CableSourceCore[] = [];
  private pairs: (() => [string, string])[] = [];
  private screens: (() => string[])[] = [];
  constructor(private changed: () => void) {
    this.root.append(element('legend', '', 'Declared cable construction'));
    this.declared.type = 'checkbox';
    field(this.root, 'Complete part construction declared', this.declared);
    this.declared.onchange = () => {
      this.show();
      changed();
    };
    this.addPair.onclick = () => {
      const value = this.entries();
      value.pairs.push(['', '']);
      this.render(value);
      changed();
    };
    this.addScreen.onclick = () => {
      const value = this.entries();
      value.screens.push([]);
      this.render(value);
      changed();
    };
    this.root.append(
      element(
        'p',
        'settings-note',
        'Declaring an empty list means no pairs or screens. Unknown construction stays unverified. These groups never create project construction or bonds.',
      ),
      this.groups,
      this.addPair,
      this.addScreen,
    );
    this.show();
  }
  bind(value: CableSourceConstruction | null, cores: CableSourceCore[]) {
    this.cores = cores;
    this.declared.checked = value !== null;
    this.render(value ?? { pairs: [], screens: [] });
    this.show();
  }
  refresh(cores: CableSourceCore[]) {
    const value = this.entries();
    this.cores = cores;
    this.render(value);
  }
  private show() {
    for (const e of [this.groups, this.addPair, this.addScreen]) e.hidden = !this.declared.checked;
  }
  private choices() {
    return this.cores.map((c, i) => ({ id: c.id, label: c.designation || `Part core ${i + 1}` }));
  }
  private render(value: CableSourceConstruction) {
    this.groups.replaceChildren();
    this.pairs = [];
    this.screens = [];
    value.pairs.forEach((pair, i) => {
      const row = element('fieldset', 'settings-form');
      row.append(element('legend', '', `Declared pair ${i + 1}`));
      const selectors = pair.map((id, j) => {
        const select = element('select', 'property-input'),
          choices = this.choices();
        if (id && !choices.some((c) => c.id === id))
          choices.push({ id, label: 'Removed part core — choose again' });
        options(select, [{ id: '', label: 'Choose explicitly' }, ...choices], id);
        field(row, `Declared pair ${i + 1} core ${j + 1}`, select);
        select.onchange = this.changed;
        return select;
      });
      const remove = element('button', 'plain', `Remove declared pair ${i + 1}`);
      remove.onclick = () => {
        const v = this.entries();
        v.pairs.splice(i, 1);
        this.render(v);
        this.changed();
      };
      row.append(remove);
      this.groups.append(row);
      this.pairs.push(() => [selectors[0].value, selectors[1].value]);
    });
    value.screens.forEach((screen, i) => {
      const row = element('fieldset', 'settings-form');
      row.append(element('legend', '', `Declared screen ${i + 1}`));
      const choices = this.choices();
      for (const id of screen)
        if (!choices.some((c) => c.id === id))
          choices.push({ id, label: 'Removed part core — remove this coverage reference' });
      const checks = choices.map((c) => {
        const box = element('input');
        box.type = 'checkbox';
        box.checked = screen.includes(c.id);
        field(row, `Declared screen ${i + 1} covers ${c.label}`, box);
        box.onchange = this.changed;
        return { id: c.id, box };
      });
      const remove = element('button', 'plain', `Remove declared screen ${i + 1}`);
      remove.onclick = () => {
        const v = this.entries();
        v.screens.splice(i, 1);
        this.render(v);
        this.changed();
      };
      row.append(remove);
      this.groups.append(row);
      this.screens.push(() => checks.filter((c) => c.box.checked).map((c) => c.id));
    });
    this.updateAvailability();
  }
  private entries(): CableSourceConstruction {
    return { pairs: this.pairs.map((r) => r()), screens: this.screens.map((r) => r()) };
  }
  value(): CableSourceConstruction | null {
    return this.declared.checked ? this.entries() : null;
  }
  updateAvailability(blocked = false) {
    this.addPair.disabled = blocked || this.pairs.length >= 128;
    this.addScreen.disabled = blocked || this.screens.length >= 256;
  }
}
