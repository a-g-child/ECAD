/** Immutable profile copies with explicit schematic contact and alternate-face geometry. */
import type { ConnectorProfile, LabelReview } from '../../bridge/connection-label-types';
import { element } from '../../shared/controls/ui';
import {
  dimension,
  dimensionPaths,
  readDimension,
  writeDimension,
} from '../../shared/controls/dimensions';
import { field, onFieldEdit, options } from '../../shared/controls/form-fields';
export { field, options } from '../../shared/controls/form-fields';
export class ConnectorProfileControls {
  readonly root = element('section', 'settings-form');
  private name = element('input', 'property-input');
  private source = element('input', 'property-input');
  private face = element('select', 'property-input');
  private alternate = element('input');
  private outlines = element('textarea', 'property-input');
  private oppositeOutlines = element('textarea', 'property-input');
  private contacts = element('div', 'settings-form');
  private error = element('p', 'settings-error');
  private data: ConnectorProfile | null = null;
  private row: LabelReview | null = null;
  private readers: (() => ConnectorProfile['contacts'][number])[] = [];
  private oppositeReaders: (() => [string, [string, string]])[] = [];
  constructor(private changed: () => void) {
    field(this.root, 'Profile name', this.name);
    field(this.root, 'Profile source', this.source);
    field(this.root, 'Profile reference face', this.face);
    options(
      this.face,
      ['mating', 'wiring', 'front', 'rear'].map((id) => ({ id, label: id })),
      'mating',
    );
    this.alternate.type = 'checkbox';
    field(this.root, 'Explicit opposite face', this.alternate);
    this.outlines.rows = 3;
    this.oppositeOutlines.rows = 3;
    field(this.root, 'Reference outlines (µm; x,y; x,y on each line)', this.outlines);
    field(this.root, 'Opposite outlines (µm; x,y; x,y on each line)', this.oppositeOutlines);
    dimensionPaths(
      this.outlines,
      'Reference outlines (µm; x,y; x,y on each line)',
      this.outlines.parentElement!.firstElementChild as HTMLElement,
    );
    dimensionPaths(
      this.oppositeOutlines,
      'Opposite outlines (µm; x,y; x,y on each line)',
      this.oppositeOutlines.parentElement!.firstElementChild as HTMLElement,
    );
    this.root.append(this.contacts);
    const add = element('button', 'plain', 'Add profile contact');
    add.type = 'button';
    add.onclick = () =>
      this.change(() => {
        if (!this.data || !this.row) return;
        const data = this.value();
        if (data.contacts.length >= 128) throw new Error('Use at most 128 contacts');
        const id = this.row.contacts.find((id) => !data.contacts.some((c) => c.id === id))!;
        data.contacts.push({
          id,
          identifier: String(data.contacts.length + 1),
          position: ['0', String(data.contacts.length * 3000)],
          radius: '800',
          kind: 'generic',
        });
        if (data.opposite)
          data.opposite.positions.push([id, ['0', String(data.contacts.length * 3000)]]);
        this.bind(this.row, data);
        this.changed();
      });
    this.root.append(add, this.error);
    this.error.setAttribute('role', 'alert');
    onFieldEdit(this.root, this.changed);
    this.alternate.onchange = () =>
      this.change(() => {
        if (!this.data || !this.row) return;
        const data = this.value(false);
        data.opposite = this.alternate.checked
          ? { positions: data.contacts.map((c) => [c.id, [...c.position]]), outlines: [] }
          : null;
        this.bind(this.row, data);
      });
  }
  bind(row: LabelReview, source?: ConnectorProfile) {
    this.row = row;
    const xs = ['-9000', '-6000', '-3000', '0', '3000', '6000', '9000'];
    const opposite = ['9000', '6000', '3000', '0', '-3000', '-6000', '-9000'];
    this.data = source
      ? structuredClone(source)
      : {
          key: row.new_profile,
          name: 'Generic seven',
          source:
            'Project schematic; generic seven-contact arrangement with explicitly authored faces',
          reference_face: 'mating',
          contacts: xs.map((x, i) => ({
            id: row.contacts[i],
            identifier: String(i + 1),
            position: [x, '0'],
            radius: '800',
            kind: 'generic',
          })),
          outlines: [],
          opposite: {
            positions: opposite.map((x, i) => [row.contacts[i], [x, '2000']]),
            outlines: [],
          },
        };
    this.data.contacts.sort(
      (a, b) =>
        new Intl.Collator('en', { numeric: true }).compare(a.identifier, b.identifier) ||
        a.id.localeCompare(b.id),
    );
    this.data.key = row.new_profile;
    this.name.value = this.data.name;
    this.source.value = this.data.source;
    this.face.value = this.data.reference_face;
    this.alternate.checked = !!this.data.opposite;
    const paths = (p: [string, string][][]) =>
      p.map((path) => path.map((p) => p.join(',')).join('; ')).join('\n');
    writeDimension(this.outlines, paths(this.data.outlines));
    writeDimension(this.oppositeOutlines, paths(this.data.opposite?.outlines ?? []));
    this.oppositeOutlines.parentElement!.hidden = !this.data.opposite;
    this.contacts.replaceChildren();
    this.readers = [];
    this.oppositeReaders = [];
    for (const [i, c] of this.data.contacts.entries()) {
      const box = element('fieldset');
      box.append(element('legend', '', `Contact ${i + 1} · ${c.id}`));
      const name = element('input', 'property-input');
      name.value = c.identifier;
      field(box, `Contact ${i + 1} identifier`, name);
      const coords = [...c.position, c.radius].map((v, j) => {
        const n = dimension(
          element('input', 'property-input'),
          `Contact ${i + 1} ${['X', 'Y', 'radius'][j]} (µm)`,
        );
        writeDimension(n, v);
        field(box, `Contact ${i + 1} ${['X', 'Y', 'radius'][j]} (µm)`, n);
        return n;
      });
      const kind = element('select', 'property-input');
      options(
        kind,
        ['generic', 'pin', 'socket'].map((id) => ({ id, label: id })),
        c.kind,
      );
      field(box, `Contact ${i + 1} type`, kind);
      this.readers.push(() => ({
        id: c.id,
        identifier: name.value,
        position: [readDimension(coords[0]), readDimension(coords[1])],
        radius: readDimension(coords[2]),
        kind: kind.value,
      }));
      if (this.data.opposite) {
        const p = this.data.opposite.positions.find(([id]) => id === c.id)![1];
        const fields = p.map((v, j) => {
          const n = dimension(
            element('input', 'property-input'),
            `Contact ${i + 1} opposite ${j ? 'Y' : 'X'} (µm)`,
          );
          writeDimension(n, v);
          field(box, `Contact ${i + 1} opposite ${j ? 'Y' : 'X'} (µm)`, n);
          return n;
        });
        this.oppositeReaders.push(() => [
          c.id,
          [readDimension(fields[0]), readDimension(fields[1])],
        ]);
      }
      const remove = element('button', 'plain', `Remove contact ${i + 1}`);
      remove.type = 'button';
      remove.onclick = () =>
        this.change(() => {
          const data = this.value();
          data.contacts = data.contacts.filter((v) => v.id !== c.id);
          if (data.opposite)
            data.opposite.positions = data.opposite.positions.filter(([id]) => id !== c.id);
          this.bind(row, data);
          this.changed();
        });
      box.append(remove);
      this.contacts.append(box);
    }
  }
  private change(run: () => void) {
    this.changed();
    try {
      run();
      this.error.textContent = '';
    } catch (e) {
      this.error.textContent = String(e);
    }
  }
  value(includeAlternate = true): ConnectorProfile {
    const paths = (v: string): [string, string][][] =>
      v.trim()
        ? v
            .split(/\r?\n/)
            .filter((v) => v.trim())
            .map((line) =>
              line.split(';').map((v) => {
                const p = v.split(',').map((v) => v.trim());
                if (p.length !== 2 || !p.every((n) => /^[+-]?\d+$/.test(n)))
                  throw new Error(
                    'Enter valid coordinate pairs using the selected measurement unit',
                  );
                return [p[0], p[1]];
              }),
            )
        : [];
    return {
      ...this.data!,
      name: this.name.value,
      source: this.source.value,
      reference_face: this.face.value,
      contacts: this.readers.map((r) => r()),
      outlines: paths(readDimension(this.outlines)),
      opposite:
        includeAlternate && this.data?.opposite
          ? {
              positions: this.oppositeReaders.map((r) => r()),
              outlines: paths(readDimension(this.oppositeOutlines)),
            }
          : null,
    };
  }
}
