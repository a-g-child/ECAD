/** Manufacturer catalogue results use the shared column visibility, filtering, ordering and width controls. */
import { element, commandButton } from '../shared/controls/ui';
import { ManufacturerThumbnails } from './manufacturer-thumbnails';
import { CatalogueGrid } from '../shared/controls/catalogue-grid';
import type { ManufacturerPart } from '../bridge/manufacturer-part-types';
import type { ManufacturerLibraryData } from '../bridge/manufacturer-library-types';
type Mode = 'list' | 'thumbnails';
const defaults = ['Manufacturer', 'Series', 'Model', 'Part number', 'Connections', 'Revision'];
const extras = [
  'Internal part number',
  'Internal details',
  'Description',
  'Classification',
  'Datasheets',
  'Suppliers',
  'Supplier part numbers',
  'Supplier details',
  'Default symbol',
  '2D drawings',
  '3D models',
  'Declaration source',
];
export class ManufacturerResults {
  readonly root = element('section', 'cable-library-results catalogue-results');
  private table = element('table', 'cable-library-table');
  private viewport = element('div', 'catalogue-results-viewport');
  private thumbnails: ManufacturerThumbnails;
  private modes = new Map<Mode, HTMLButtonElement>();
  private mode: Mode = 'list';
  private scroll: Record<Mode, number> = { list: 0, thumbnails: 0 };
  private query = '';
  private heading = element('h3');
  private body = element('tbody');
  private empty = element(
    'p',
    'settings-note',
    'No parts match. Create a part, or duplicate an existing declaration from Project declarations.',
  );
  private grid: CatalogueGrid;
  private data: ManufacturerLibraryData | null = null;
  private rows: ManufacturerPart[] = [];
  private selected: string | null = null;
  private locked = false;
  constructor(
    private search: HTMLInputElement,
    private choose: (part: ManufacturerPart) => boolean,
  ) {
    this.thumbnails = new ManufacturerThumbnails(choose);
    const table = this.table;
    table.setAttribute('aria-label', 'Manufacturer parts');
    this.grid = new CatalogueGrid(
      table,
      'ecad.manufacturer-columns.v1',
      defaults,
      extras,
      [21, 17, 17, 22, 11, 12],
      [12, 10, 10, 12, 10, 10],
      () => {
        this.scroll = { list: 0, thumbnails: 0 };
        this.render();
      },
    );
    table.append(this.body);
    const bar = element('div', 'cable-results-heading');
    bar.classList.add('catalogue-result-views');
    try {
      if (localStorage.getItem('ecad.manufacturer-library.view') === 'thumbnails')
        this.mode = 'thumbnails';
    } catch {
      /* Session preferences remain usable without storage. */
    }
    const modes = element('span');
    modes.setAttribute('role', 'group');
    modes.setAttribute('aria-label', 'Manufacturer result view');
    for (const [mode, label] of [
      ['list', 'List view'],
      ['thumbnails', 'Thumbnail view'],
    ] as const) {
      const button = commandButton(label, mode === 'list' ? 'table' : 'grid', '');
      button.onclick = () => {
        this.scroll[this.mode] = this.viewport.scrollTop;
        this.mode = mode;
        try {
          localStorage.setItem('ecad.manufacturer-library.view', mode);
        } catch {
          /* Keep the session choice. */
        }
        this.render();
      };
      modes.append(button);
      this.modes.set(mode, button);
    }
    bar.append(this.heading, modes, search, this.grid.tools);
    this.root.append(bar, this.grid.filterBar, this.viewport);
  }
  setData(data: ManufacturerLibraryData) {
    this.data = data;
  }
  update(rows: ManufacturerPart[], data: ManufacturerLibraryData, selected: string | null) {
    this.scroll[this.mode] = this.search.value === this.query ? this.viewport.scrollTop : 0;
    if (this.search.value !== this.query) this.scroll = { list: 0, thumbnails: 0 };
    this.query = this.search.value;
    this.rows = rows;
    this.data = data;
    this.selected = selected;
    this.render();
  }
  highlight(key: string | null) {
    this.selected = key;
    this.thumbnails.highlight(key);
    for (const row of this.body.rows)
      this.grid.markResult(row, row.dataset.partKey!, row.dataset.partKey === key);
  }
  controls(locked: boolean, composing: boolean) {
    this.locked = locked;
    this.grid.controls(composing);
    this.thumbnails.controls(locked);
    for (const b of this.modes.values()) b.disabled = composing;
    for (const b of this.body.querySelectorAll('button')) b.disabled = locked;
    for (const b of this.root.querySelectorAll<HTMLButtonElement>('thead button'))
      b.disabled = composing;
    for (const b of this.grid.tools.querySelectorAll('button')) b.disabled = composing;
  }
  value(p: ManufacturerPart, key: string): string {
    const d = this.data?.details[p.key],
      r = d?.record;
    switch (key) {
      case 'Manufacturer':
        return p.manufacturer;
      case 'Series':
        return d?.series ?? '';
      case 'Model':
        return r?.model ?? '';
      case 'Part number':
        return p.order_code;
      case 'Connections':
        return r?.connections !== null && r?.connections !== undefined
          ? String(r.connections.length)
          : p.terminals.length
            ? String(p.terminals.length)
            : '';
      case 'Revision':
        return this.data?.numbers[p.key]
          ? `Revision ${this.data.numbers[p.key]}`
          : 'Project revision';
      case 'Internal part number':
        return r?.internal_part_number ?? '';
      case 'Internal details':
        return r?.internal_details ?? '';
      case 'Description':
        return p.description;
      case 'Classification':
        return p.kind === 'connector' ? 'Connector' : 'Device';
      case 'Datasheets':
        return r?.datasheets.map((d) => `${d.label} ${d.location}`).join(', ') ?? '';
      case 'Suppliers':
        return r?.suppliers.map((s) => s.name).join(', ') ?? '';
      case 'Supplier part numbers':
        return r?.suppliers.map((s) => s.part_number).join(', ') ?? '';
      case 'Supplier details':
        return r?.suppliers.map((s) => s.details).join(', ') ?? '';
      case 'Default symbol':
        return r?.default_symbol?.label ?? '';
      case '2D drawings':
        return (
          r?.links
            .filter((l) => l.kind === 'drawing_2d')
            .map((l) => `${l.label} ${l.location}`)
            .join(', ') ?? ''
        );
      case '3D models':
        return (
          r?.links
            .filter((l) => l.kind === 'model_3d')
            .map((l) => `${l.label} ${l.location}`)
            .join(', ') ?? ''
        );
      case 'Declaration source':
        return p.source;
      default:
        return '';
    }
  }
  matches(p: ManufacturerPart, query: string) {
    return [...defaults, ...extras]
      .map((key) => this.value(p, key))
      .join(' ')
      .toLocaleLowerCase()
      .includes(query);
  }
  private render() {
    const rows = this.rows
      .filter((p) => this.grid.matches((key) => this.value(p, key)))
      .sort((a, b) => {
        const result = this.value(a, this.grid.sort).localeCompare(
          this.value(b, this.grid.sort),
          undefined,
          { numeric: true },
        );
        return (
          (this.grid.descending ? -result : result) ||
          a.manufacturer.localeCompare(b.manufacturer) ||
          a.order_code.localeCompare(b.order_code, undefined, { numeric: true }) ||
          a.key.localeCompare(b.key)
        );
      });
    const focused =
      document.activeElement instanceof HTMLButtonElement &&
      this.thumbnails.root.contains(document.activeElement)
        ? document.activeElement.dataset.partKey
        : undefined;
    for (const [mode, button] of this.modes)
      button.setAttribute('aria-pressed', String(mode === this.mode));
    this.grid.tools.hidden = this.mode !== 'list';
    this.grid.markSort();
    if (this.mode === 'thumbnails') {
      this.thumbnails.render(rows, this.data!, this.locked);
      this.viewport.replaceChildren(this.thumbnails.root, this.empty);
    } else {
      this.body.replaceChildren(
        ...rows.map((p) => {
          const row = element('tr');
          row.dataset.partKey = p.key;
          this.grid.bindResult(row, p.key, () => !this.locked && this.choose(p));
          for (const key of this.grid.visible) {
            const cell = row.insertCell();
            if (key === 'Manufacturer') {
              const b = element('button', 'plain', p.manufacturer);
              b.setAttribute('aria-label', `${p.manufacturer} ${p.order_code}`);
              b.disabled = this.locked;
              cell.append(b);
            } else cell.textContent = this.value(p, key);
          }
          return row;
        }),
      );
      this.viewport.replaceChildren(this.table, this.empty);
    }
    this.viewport.scrollTop = this.scroll[this.mode];
    if (focused)
      this.thumbnails.root
        .querySelector<HTMLButtonElement>(`[data-part-key="${focused}"]`)
        ?.focus({ preventScroll: true });
    this.heading.textContent = `${rows.length} manufacturer part${rows.length === 1 ? '' : 's'}`;
    this.empty.hidden = !!rows.length;
    this.highlight(this.selected);
  }
}
