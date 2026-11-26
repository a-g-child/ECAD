/** Retained cable-level fields, named properties and validated portable reference photos. */
import { LibraryConstruction } from '../cable-construction/library-control';
import { CableSpecificationFields } from './cable-specification';
import { CablePropertyGroups } from './cable-property-groups';
import { CatalogueTags } from '../../shared/controls/catalogue-tags';
import { categoryPath } from './cable-browser-tree';
import { propertySection } from '../../shared/controls/property-sections';
import { commandButton, element } from '../../shared/controls/ui';
import { send, errorText } from '../../bridge/transport';
import type { CableLibraryData, CablePhoto, LibraryCable } from '../../bridge/cable-library-types';
export class CableFields {
  readonly root = element('section', 'cable-library-details');
  private name = element('input', 'property-input');
  private cores = element('input', 'property-input');
  private category = element('select', 'property-input');
  private description = element('textarea', 'property-input');
  private tags: CatalogueTags;
  private manufacturer = element('input', 'property-input');
  private part = element('input', 'property-input');
  private reference = element('input', 'property-input');
  private properties: CablePropertyGroups;
  private layout: LibraryConstruction;
  private spec: CableSpecificationFields;
  private photos = element('div', 'cable-photo-rows');
  private file = element('input');
  private photoFields: { photo: CablePhoto; caption: HTMLInputElement }[] = [];
  private generation = 0;
  loading = false;
  constructor(
    private changed: () => void,
    private report: (text: string) => void,
  ) {
    const general = propertySection('Cable type', true),
      supplier = propertySection('Manufacturer and sources'),
      photos = propertySection('Reference photos', true);
    this.layout = new LibraryConstruction(this.cores, changed);
    this.spec = new CableSpecificationFields(changed, this.cores, report);
    this.properties = new CablePropertyGroups(changed);
    this.cores.inputMode = 'numeric';
    this.tags = new CatalogueTags(changed);
    this.name.placeholder = 'e.g. Flexible power cable';
    for (const [label, input] of [
      ['Cable type name', this.name],
      ['Number of cores', this.cores],
      ['Cable category', this.category],
      ['Description', this.description],
      ['Manufacturer (optional)', this.manufacturer],
      ['Part reference (optional)', this.part],
      ['Datasheet or source (optional)', this.reference],
    ] as const) {
      input.setAttribute('aria-label', label);
      const field = element('label', 'settings-field');
      field.append(element('span', '', label), input);
      ([this.manufacturer, this.part, this.reference].some((n) => n === input)
        ? supplier
        : general
      ).append(field);
      if (input === this.description) general.append(this.tags.root);
      input.addEventListener(input === this.category ? 'change' : 'input', () => changed());
    }
    this.file.type = 'file';
    this.file.accept = 'image/png,image/jpeg';
    this.file.multiple = true;
    this.file.setAttribute('aria-label', 'Attach cable photos');
    this.file.addEventListener('change', () => void this.importPhotos());
    photos.append(
      element(
        'p',
        'settings-note',
        'Up to four PNG/JPEG photos. Embedded copies remain available when the source files move.',
      ),
      this.file,
      this.photos,
    );
    this.root.append(
      general,
      this.layout.root,
      this.spec.construction,
      this.spec.mechanical,
      this.spec.signal,
      this.spec.appearance,
      this.spec.assembly,
      supplier,
      this.properties.root,
      photos,
    );
  }
  focusName() {
    this.name.closest('details')!.open = true;
    this.name.focus();
  }
  bind(data: CableLibraryData, row: LibraryCable | null, category: string | null) {
    this.generation++;
    this.loading = false;
    this.name.value = row?.name ?? '';
    this.cores.value = row?.cores ?? '2';
    this.layout.bind(row?.layers ?? [], row?.core_layout ?? {});
    this.description.value = row?.description ?? '';
    this.tags.bind(data.revisions, row?.tags ?? []);
    this.manufacturer.value = row?.manufacturer ?? '';
    this.part.value = row?.part_number ?? '';
    this.reference.value = row?.reference ?? '';
    this.category.replaceChildren();
    for (const c of [{ id: '', name: 'Uncategorised' }, ...data.categories]) {
      const option = element('option', '', c.id ? categoryPath(data.categories, c.id) : c.name);
      option.value = c.id;
      this.category.append(option);
    }
    this.category.value = row?.category ?? category ?? '';
    this.properties.bind(row?.properties ?? [], row?.groups ?? []);
    this.spec.bind(row?.attributes ?? {});
    this.photos.replaceChildren();
    this.photoFields = [];
    for (const p of row?.photos ?? []) {
      const a = data.assets[p.asset];
      if (a) this.addPhoto({ ...a, caption: p.caption });
    }
    this.file.value = '';
  }
  value(base: string | null) {
    return {
      kind: 'save',
      base,
      name: this.name.value,
      cores: this.cores.value,
      ...this.layout.value(),
      category: this.category.value || null,
      description: this.description.value,
      tags: this.tags.value(),
      manufacturer: this.manufacturer.value,
      part_number: this.part.value,
      reference: this.reference.value,
      attributes: this.spec.value(),
      ...this.properties.value(),
      photos: this.photoFields.map(({ photo, caption }) => ({
        data: photo.data,
        caption: caption.value,
      })),
    };
  }
  controls(locked: boolean) {
    for (const n of this.root.querySelectorAll<HTMLInputElement>('input,select,textarea,button'))
      n.disabled = locked || this.loading;
  }
  private addPhoto(photo: CablePhoto) {
    const card = element('figure', 'cable-photo'),
      image = element('img'),
      caption = element('input', 'property-input');
    image.src = `data:${photo.mime};base64,${photo.data}`;
    image.alt = photo.caption || 'Cable reference photo';
    caption.value = photo.caption;
    caption.setAttribute('aria-label', `Photo ${this.photoFields.length + 1} caption`);
    caption.addEventListener('input', () => {
      image.alt = caption.value || 'Cable reference photo';
      this.changed();
    });
    const entry = { photo, caption };
    this.photoFields.push(entry);
    const remove = commandButton('Remove photo', 'delete', '');
    remove.addEventListener('click', () => {
      this.photoFields = this.photoFields.filter((p) => p !== entry);
      card.remove();
      this.labels();
      this.changed();
    });
    card.append(image, caption, remove);
    this.photos.append(card);
    this.labels();
  }
  private labels() {
    this.photoFields.forEach((p, i) =>
      p.caption.setAttribute('aria-label', `Photo ${i + 1} caption`),
    );
  }
  private async importPhotos() {
    const files = [...(this.file.files ?? [])],
      generation = this.generation;
    if (!files.length) return;
    this.loading = true;
    this.changed();
    this.controls(false);
    try {
      if (this.photoFields.length + files.length > 4)
        throw new Error('Attach at most four photos.');
      const imported: CablePhoto[] = [];
      for (const file of files) {
        if (file.size > 4 * 1024 * 1024) throw new Error('Each photo must be at most 4 MiB.');
        const data = await new Promise<string>((resolve, reject) => {
          const reader = new FileReader();
          reader.onerror = () => reject(new Error('Could not read photo.'));
          reader.onload = () => resolve(String(reader.result).split(',')[1]);
          reader.readAsDataURL(file);
        });
        const result = (await send({ type: 'import_picture', data })).imported_picture;
        if (!result || !['image/png', 'image/jpeg'].includes(result.picture.mime ?? ''))
          throw new Error('Choose a valid PNG or JPEG photo.');
        imported.push({
          data: result.picture.data,
          mime: result.picture.mime!,
          caption: file.name,
        });
      }
      if (generation === this.generation) for (const photo of imported) this.addPhoto(photo);
    } catch (e) {
      if (generation === this.generation) this.report(errorText(e));
    } finally {
      if (generation === this.generation) {
        this.loading = false;
        this.file.value = '';
        this.changed();
        this.controls(false);
      }
    }
  }
}
