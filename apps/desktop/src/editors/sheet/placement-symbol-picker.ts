import { send, inputId, errorText } from '../../bridge/transport';
import type { Context, Reply, SymbolLibraryData } from '../../bridge/types';
import { dialogFrame } from '../../shared/controls/dialog-frame';
import { element } from '../../shared/controls/ui';
import { matches, rowKey } from '../symbol-library/library-tree';
import { SymbolBodyPreview } from './symbol-body-preview';

/** Browse exact catalogue revisions over the open placement form in either desktop host. */
export function pickPlacementSymbol(
  context: Context,
  current: string,
  accept: (reply: Reply) => void,
) {
  const dialog = element('dialog', 'settings-dialog placement-symbol-picker');
  dialog.setAttribute('aria-label', 'Choose placement symbol');
  const search = element('input', 'property-input');
  search.type = 'search';
  search.placeholder = 'Search symbols, tags and pins';
  search.setAttribute('aria-label', 'Search symbol library');
  const list = element('select', 'property-input');
  list.size = 8;
  list.setAttribute('aria-label', 'Symbol revisions');
  const preview = new SymbolBodyPreview();
  const message = element('p', 'settings-note');
  message.setAttribute('role', 'status');
  const cancel = element('button', 'plain', 'Cancel');
  const choose = element('button', 'primary', 'Use symbol');
  choose.disabled = true;
  const actions = element('div', 'settings-actions');
  actions.append(cancel, choose);
  dialog.append(
    element('h2', '', 'Choose placement symbol'),
    search,
    list,
    preview.root,
    message,
    actions,
  );
  dialogFrame(dialog, 'symbols', choose, cancel);
  document.body.append(dialog);
  dialog.onclose = () => dialog.remove();
  cancel.onclick = () => dialog.close();
  let busy = false;
  dialog.oncancel = (event) => {
    if (busy) event.preventDefault();
  };
  dialog.showModal();
  search.focus();
  let data: SymbolLibraryData;
  const selected = () => data?.revisions.find((r) => rowKey(r) === list.value);
  const update = () => {
    const row = selected();
    preview.render(row?.body, false, row?.body.name);
    choose.disabled = busy || !row;
  };
  const filter = () => {
    if (!data) return;
    const previous = list.value;
    const rows = data.revisions
      .filter((r) => !r.removed && matches(data, r, search.value))
      .sort(
        (a, b) =>
          a.body.name.localeCompare(b.body.name, undefined, { numeric: true }) ||
          Number(b.number) - Number(a.number),
      );
    list.replaceChildren(
      ...rows.map(
        (r) =>
          new Option(
            [
              r.body.name,
              r.number && 'Revision ' + r.number,
              r.source,
              r.recommended && 'Recommended',
            ]
              .filter(Boolean)
              .join(' · '),
            rowKey(r),
          ),
      ),
    );
    list.value = rows.some((r) => rowKey(r) === previous)
      ? previous
      : rows.length
        ? rowKey(rows.find((r) => r.body.key === current) ?? rows[0])
        : '';
    message.textContent = rows.length ? '' : 'No matching symbols';
    update();
  };
  search.oninput = filter;
  list.onchange = update;
  choose.onclick = async () => {
    const row = selected();
    if (!row || busy) return;
    busy = true;
    search.disabled = list.disabled = choose.disabled = cancel.disabled = true;
    try {
      const reply = await send({
        type: 'symbol_library',
        request: {
          operation: 'mutate',
          action: 'library.symbols.place',
          context,
          input: inputId(),
          values: { key: row.body.key, source: row.source },
        },
      });
      accept(reply);
      dialog.close();
    } catch (error) {
      message.textContent = errorText(error);
    } finally {
      busy = false;
      search.disabled = list.disabled = cancel.disabled = false;
      update();
    }
  };
  void send({ type: 'symbol_library', request: { operation: 'query' } })
    .then((reply) => {
      if (!dialog.open) return;
      if (!reply.symbol_library) throw new Error('The symbol catalogue is unavailable.');
      data = reply.symbol_library;
      filter();
    })
    .catch((error) => {
      message.textContent = errorText(error);
    });
}
