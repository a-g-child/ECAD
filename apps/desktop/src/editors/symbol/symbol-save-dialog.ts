import { dialogFrame } from '../../shared/controls/dialog-frame';
import { errorText } from '../../bridge/transport';
/** Save-as-new review retains its raw name/destination when publication fails. */
import { element } from '../../shared/controls/ui';
export class SymbolSaveDialog {
  private dialog = element('dialog', 'settings-dialog');
  private name = element('input', 'property-input');
  private destination = element('select', 'property-input');
  private error = element('p', 'settings-error');
  private save = element('button', 'plain', 'Save new symbol');
  private cancel = element('button', 'plain', 'Cancel');
  private busy = false;
  constructor(
    name: string,
    destination: 'project' | 'library',
    private owner: {
      submit: (name: string, destination: string) => Promise<void>;
      cancel: () => void;
    },
  ) {
    this.dialog.setAttribute('aria-label', 'Save as new symbol');
    this.name.value = `${name} copy`;
    this.name.setAttribute('aria-label', 'New symbol name');
    this.destination.setAttribute('aria-label', 'Save new symbol to');
    for (const [value, label] of [
      ['library', 'Symbol library'],
      ['project', 'Current project'],
    ]) {
      const option = element('option', '', label);
      option.value = value;
      this.destination.append(option);
    }
    this.destination.value = destination;
    const actions = element('div', 'settings-actions');
    actions.append(this.cancel, this.save);
    this.error.setAttribute('role', 'alert');
    const nameField = element('label', 'settings-field');
    nameField.append(element('span', '', 'Name'), this.name);
    const destinationField = element('label', 'settings-field');
    destinationField.append(element('span', '', 'Save to'), this.destination);
    this.dialog.append(
      element('h2', '', 'Save as new symbol'),
      nameField,
      destinationField,
      element(
        'p',
        'settings-note',
        'Creates a separate symbol. The source draft and its history stay open.',
      ),
      this.error,
      actions,
    );
    dialogFrame(this.dialog, 'save', this.save, this.cancel);
    this.dialog.addEventListener('cancel', (e) => {
      e.preventDefault();
      if (!this.busy) this.owner.cancel();
    });
    this.cancel.addEventListener('click', () => this.owner.cancel());
    this.save.addEventListener('click', () => void this.submit());
    this.dialog.addEventListener('keydown', (e) => {
      if (e.key === 'Enter' && !e.isComposing && !e.repeat) {
        e.preventDefault();
        void this.submit();
      }
    });
  }
  show() {
    document.body.append(this.dialog);
    this.dialog.showModal();
    this.name.focus();
    this.name.select();
  }
  close() {
    this.dialog.close();
    this.dialog.remove();
  }
  private async submit() {
    if (this.busy) return;
    if (!this.name.value.trim()) {
      this.error.textContent = 'Enter a name for the new symbol';
      this.name.focus();
      return;
    }
    this.busy = true;
    this.error.textContent = '';
    for (const control of [this.name, this.destination, this.save, this.cancel])
      control.disabled = true;
    try {
      await this.owner.submit(this.name.value, this.destination.value);
      this.close();
    } catch (e) {
      this.error.textContent = errorText(e);
    } finally {
      this.busy = false;
      for (const control of [this.name, this.destination, this.save, this.cancel])
        control.disabled = false;
    }
  }
}
