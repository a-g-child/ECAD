/** Embedded catalogue reference photo with compact controls and classification placeholders. */
import { element, commandButton, icon } from '../shared/controls/ui';
import { send, errorText } from '../bridge/transport';
import type { ManufacturerLibraryDetails } from '../bridge/manufacturer-library-types';
export class ManufacturerPicture {
  readonly root = element('fieldset', 'settings-form catalogue-form');
  private file = element('input');
  private slot = element('figure', 'catalogue-picture');
  private image = element('img');
  private placeholder = element('div', 'catalogue-picture-placeholder');
  private upload = commandButton('Add part picture', 'picture', '');
  private remove = commandButton('Remove part picture', 'delete', '');
  private picture: ManufacturerLibraryDetails['picture'] = null;
  private generation = 0;
  loading = false;
  constructor(
    private changed: () => void,
    private report: (message: string) => void,
    private settled: () => void,
  ) {
    this.root.append(element('legend', '', 'Reference picture'));
    this.file.type = 'file';
    this.file.accept = 'image/png,image/jpeg';
    this.file.hidden = true;
    this.file.setAttribute('aria-label', 'Part reference picture');
    this.file.onchange = () => void this.importPicture();
    this.upload.onclick = () => this.file.click();
    this.image.alt = 'Part reference picture';
    this.remove.onclick = () => {
      this.picture = null;
      this.show();
      this.changed();
    };
    const actions = element('div', 'catalogue-picture-actions');
    actions.append(this.upload, this.remove);
    this.slot.append(this.image, this.placeholder, actions);
    this.root.append(this.slot, this.file);
    this.slot.title =
      'Optional PNG/JPEG up to 4 MiB and 4 megapixels. An embedded copy is saved with this library revision.';
    this.setKind('device');
    this.show();
  }
  setKind(kind: string) {
    const connector = kind === 'connector';
    const label = connector ? 'Connector — no reference picture' : 'Device — no reference picture';
    this.placeholder.replaceChildren(
      icon(connector ? 'pinPoint' : 'parts'),
      element('span', '', label),
    );
  }
  bind(picture: ManufacturerLibraryDetails['picture']) {
    this.generation++;
    this.loading = false;
    this.picture = picture ? { ...picture } : null;
    this.file.value = '';
    this.show();
  }
  value() {
    return this.picture ? { ...this.picture } : null;
  }
  controls(locked: boolean, composing: boolean) {
    this.root.disabled = locked;
    this.file.disabled = this.upload.disabled = this.remove.disabled = this.loading || composing;
  }
  private show() {
    this.image.hidden = !this.picture;
    this.placeholder.hidden = !!this.picture;
    this.remove.hidden = !this.picture;
    const label = this.picture ? 'Replace part picture' : 'Add part picture';
    this.upload.title = label;
    this.upload.setAttribute('aria-label', label);
    if (this.picture) this.image.src = `data:${this.picture.mime};base64,${this.picture.data}`;
    else this.image.removeAttribute('src');
  }
  private async importPicture() {
    const file = this.file.files?.[0];
    if (!file) return;
    const generation = this.generation;
    this.loading = true;
    this.changed();
    this.settled();
    try {
      if (file.size > 4 * 1024 * 1024) throw new Error('Choose a reference picture up to 4 MiB.');
      const data = await new Promise<string>((resolve, reject) => {
        const reader = new FileReader();
        reader.onerror = () => reject(new Error('Could not read the reference picture.'));
        reader.onload = () => resolve(String(reader.result).split(',')[1]);
        reader.readAsDataURL(file);
      });
      const imported = (await send({ type: 'import_picture', data })).imported_picture?.picture;
      if (!imported || !['image/png', 'image/jpeg'].includes(imported.mime ?? ''))
        throw new Error('Choose a valid PNG or JPEG reference picture.');
      if (generation === this.generation) {
        this.picture = { data: imported.data, mime: imported.mime! };
        this.show();
        this.report('');
      }
    } catch (e) {
      if (generation === this.generation) this.report(errorText(e));
    } finally {
      if (generation === this.generation) {
        this.loading = false;
        this.file.value = '';
        this.settled();
      }
    }
  }
}
