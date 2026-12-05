/** Photo-backed exact-revision cards with the same keyboard browsing as symbol previews. */
import { element, icon } from '../shared/controls/ui';
import type { ManufacturerPart } from '../bridge/manufacturer-part-types';
import type { ManufacturerLibraryData } from '../bridge/manufacturer-library-types';
export class ManufacturerThumbnails {
  readonly root = element('div', 'catalogue-thumbnail-grid');
  constructor(private choose: (part: ManufacturerPart) => boolean) {
    this.root.setAttribute('role', 'group');
    this.root.setAttribute('aria-label', 'Manufacturer part previews');
  }
  render(rows: ManufacturerPart[], data: ManufacturerLibraryData, locked: boolean) {
    this.root.replaceChildren(...rows.map((p) => this.card(p, data, locked)));
  }
  highlight(key: string | null) {
    for (const card of this.root.querySelectorAll<HTMLButtonElement>('button')) {
      const selected = card.dataset.partKey === key;
      card.classList.toggle('selected', selected);
      card.setAttribute('aria-pressed', String(selected));
    }
  }
  controls(locked: boolean) {
    for (const b of this.root.querySelectorAll<HTMLButtonElement>('button')) b.disabled = locked;
  }
  private card(p: ManufacturerPart, data: ManufacturerLibraryData, locked: boolean) {
    const details = data.details[p.key];
    const record = details?.record;
    const card = element('button', 'catalogue-thumbnail');
    card.type = 'button';
    card.dataset.partKey = p.key;
    card.setAttribute('aria-label', `${p.manufacturer} ${p.order_code}`);
    card.disabled = locked;
    const art = element('span', 'catalogue-thumbnail-art');
    art.setAttribute('aria-hidden', 'true');
    if (details?.picture) {
      const image = element('img');
      image.alt = '';
      image.loading = 'lazy';
      image.decoding = 'async';
      image.src = `data:${details.picture.mime};base64,${details.picture.data}`;
      art.append(image);
    } else {
      art.append(icon(p.kind === 'connector' ? 'pinPoint' : 'parts'));
      art.title =
        p.kind === 'connector'
          ? 'Connector — no reference picture'
          : 'Device — no reference picture';
    }
    const revision = data.numbers[p.key] ? `Revision ${data.numbers[p.key]}` : 'Project revision';
    card.append(
      art,
      element('strong', 'catalogue-thumbnail-name', p.order_code),
      element('span', 'settings-note', p.manufacturer),
      element(
        'span',
        'settings-note',
        [details?.series, record?.model].filter(Boolean).join(' · '),
      ),
      element('span', 'settings-note', revision),
    );
    card.onclick = () => this.choose(p);
    card.onkeydown = (event) => {
      if (
        event.isComposing ||
        !['ArrowDown', 'ArrowUp', 'ArrowLeft', 'ArrowRight', 'Home', 'End'].includes(event.key)
      )
        return;
      event.preventDefault();
      const cards = [...this.root.querySelectorAll<HTMLButtonElement>('button')];
      const index =
        event.key === 'Home'
          ? 0
          : event.key === 'End'
            ? cards.length - 1
            : cards.indexOf(card) + (['ArrowDown', 'ArrowRight'].includes(event.key) ? 1 : -1);
      const next = cards[index];
      if (next && !next.disabled) {
        next.click();
        next.focus();
      }
    };
    return card;
  }
}
