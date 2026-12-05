/** Exact connector operations share the normal registered action and document revision. */
import type { Context, Reply, Snapshot } from '../../bridge/types';
import { dialogFrame } from '../../shared/controls/dialog-frame';
import { element } from '../../shared/controls/ui';
import { field } from '../../shared/controls/form-fields';
import { send, inputId, errorText } from '../../bridge/transport';
export function openConnectorDialog(
  snapshot: Snapshot,
  context: Context,
  apply: (r: Reply) => Promise<void>,
) {
  const dialog = element('dialog', 'settings-dialog');
  dialog.setAttribute('aria-label', 'Connectors and cable attachments');
  const form = element('form', 'settings-form');
  const mode = element('select', 'property-input');
  mode.setAttribute('aria-label', 'Connector operation');
  mode.append(
    new Option('Connect cable', 'cable'),
    new Option('Assign overview to detailed connector', 'assign'),
    new Option('Declare equipment port', 'group'),
    new Option('Unused contacts', 'unused'),
  );
  const content = element('div', 'metadata-fields');
  const error = element('p', 'settings-error');
  error.setAttribute('role', 'alert');
  const save = element('button', 'plain', 'Apply');
  save.type = 'submit';
  const cancel = element('button', 'plain', 'Cancel');
  cancel.type = 'button';
  cancel.onclick = () => dialog.close();
  const actions = element('div', 'settings-actions');
  actions.append(cancel, save);
  const sources = snapshot.scene.filter(
    (r) => r.target.kind === 'symbol' && r.view === context.view,
  );
  const selected = context.selection.find((t) => t.kind === 'symbol');
  let value: () => object = () => ({});
  const select = (label: string, rows: { id: string; name: string }[]) => {
    const input = element('select', 'property-input');
    input.setAttribute('aria-label', label);
    for (const row of rows) input.append(new Option(row.name, row.id));
    field(content, label, input);
    return input;
  };
  const text = (label: string, initial: string) => {
    const input = element('input', 'property-input');
    input.setAttribute('aria-label', label);
    input.value = initial;
    input.required = true;
    field(content, label, input);
    return input;
  };
  const paint = () => {
    content.replaceChildren();
    error.textContent = '';
    if (mode.value === 'cable') {
      const rows = sources
        .filter((r) => r.symbol?.cable_attachment || r.symbol?.single_contact)
        .map((r) => ({
          id: r.target.id,
          name: r.label,
        }));
      const a = select('Cable end A', rows),
        b = select('Cable end B', rows);
      if (selected && rows.some((r) => r.id === selected.id)) a.value = selected.id;
      b.value = rows.find((r) => r.id !== a.value)?.id ?? '';
      const designation = text('Cable designation', '-W1');
      let n = 1;
      while (snapshot.objects.some((r) => r.target.kind === 'cable' && r.label === `-W${n}`)) n++;
      designation.value = `-W${n}`;
      const mapping = select('Core connections', [
        { id: 'automatic', name: 'Automatic — match contact references' },
        { id: 'custom', name: 'Define on a detailed sheet' },
      ]);
      const note = element('p', 'inspector-note');
      content.append(note);
      const single = (id: string) =>
        sources.find((r) => r.target.id === id)?.symbol?.single_contact === true;
      const update = () => {
        const overview = single(a.value);
        for (const option of b.options)
          option.disabled = option.value === a.value || single(option.value) !== overview;
        if (!b.selectedOptions.length || b.selectedOptions[0].disabled)
          b.value = [...b.options].find((o) => !o.disabled)?.value ?? '';
        mapping.closest('label')!.hidden = overview;
        note.textContent = overview
          ? 'The overview starts with no cores. Assign the detailed connectors to compare their wiring.'
          : 'Automatic connects matching contact references. Unmatched ends stay unresolved.';
        save.disabled = !a.value || !b.value;
      };
      a.onchange = update;
      update();
      value = () =>
        single(a.value)
          ? { kind: 'overview', a: a.value, b: b.value, name: designation.value }
          : {
              kind: 'cable',
              a: a.value,
              b: b.value,
              name: designation.value,
              automatic: mapping.value === 'automatic',
            };
    } else if (mode.value === 'assign') {
      const singles = sources.filter((r) => r.symbol?.single_contact);
      const overview = select(
        'Overview symbol',
        singles.map((r) => ({ id: r.target.id, name: r.label })),
      );
      if (selected && singles.some((r) => r.target.id === selected.id))
        overview.value = selected.id;
      const detail = select('Detailed connector', [
        { id: '', name: 'Unassigned' },
        ...snapshot.objects
          .filter((r) => r.target.kind === 'device')
          .map((r) => ({ id: r.target.id, name: r.label })),
      ]);
      const sync = () => {
        detail.value =
          singles.find((r) => r.target.id === overview.value)?.symbol?.overview_device ?? '';
      };
      overview.onchange = sync;
      sync();
      value = () => ({ kind: 'assign', symbol: overview.value, device: detail.value || null });
      save.disabled = !singles.length;
    } else if (mode.value === 'group') {
      const rows = sources
        .filter((r) => !r.symbol?.cable_attachment)
        .map((r) => ({ id: r.target.id, name: r.label }));
      const symbol = select('Detailed symbol', rows);
      if (selected && rows.some((r) => r.id === selected.id)) symbol.value = selected.id;
      const name = text('Connector name', 'J1');
      content.append(
        element(
          'p',
          'inspector-note',
          'The pins in this symbol become a named port on its existing equipment. Place a cable-connector symbol of that same device to show the port in an overview.',
        ),
      );
      value = () => ({ kind: 'group', symbol: symbol.value, name: name.value });
      save.disabled = !rows.length;
    } else {
      const group = select(
        'Connector',
        snapshot.connectors.map((c) => ({ id: `${c.device}:${c.id}`, name: c.label })),
      );
      const contacts = element('div', 'metadata-fields');
      content.append(contacts);
      let fields: { id: string; input: HTMLInputElement }[] = [];
      const paintContacts = () => {
        contacts.replaceChildren();
        fields = [];
        const current = snapshot.connectors.find((c) => `${c.device}:${c.id}` === group.value);
        for (const [id, label, unused] of current?.contacts ?? []) {
          const input = element('input');
          input.type = 'checkbox';
          input.checked = unused;
          input.setAttribute('aria-label', `Contact ${label} unused`);
          field(contacts, `Contact ${label} unused`, input);
          fields.push({ id, input });
        }
      };
      group.onchange = paintContacts;
      paintContacts();
      content.append(
        element(
          'p',
          'inspector-note',
          'Checked contacts are explicitly externally unused. Unchecked, unconnected contacts remain unresolved. Disconnect wiring before marking a contact unused.',
        ),
      );
      value = () => ({
        kind: 'unused',
        device: group.value.split(':')[0],
        connector: group.value.split(':')[1],
        terminals: fields.filter((f) => f.input.checked).map((f) => f.id),
      });
      save.disabled = !snapshot.connectors.length;
    }
  };
  mode.onchange = paint;
  if (
    selected &&
    sources.find((r) => r.target.id === selected.id)?.symbol?.cable_attachment === false
  )
    mode.value = sources.find((r) => r.target.id === selected.id)?.symbol?.single_contact
      ? 'assign'
      : 'group';
  form.append(element('h2', '', 'Connectors and cable attachments'));
  field(form, 'Operation', mode);
  form.append(content, error, actions);
  dialog.append(form);
  dialogFrame(dialog, 'devicePart', save, cancel, form);
  let composing = false;
  form.addEventListener('compositionstart', () => {
    composing = true;
    save.disabled = true;
  });
  form.addEventListener('compositionend', () => {
    composing = false;
    save.disabled = false;
  });
  dialog.addEventListener('keydown', (e) => {
    if ((e.repeat || e.isComposing) && ['Enter', 'Escape'].includes(e.key)) e.preventDefault();
  });
  let busy = false;
  form.onsubmit = async (event) => {
    event.preventDefault();
    if (busy || composing) return;
    busy = true;
    save.disabled = cancel.disabled = mode.disabled = true;
    content.inert = true;
    try {
      const reply = await send({
        type: 'connector_edit',
        context,
        edit: value(),
        input: inputId(),
      });
      dialog.close();
      await apply(reply);
    } catch (e) {
      error.textContent = errorText(e);
    } finally {
      busy = false;
      save.disabled = cancel.disabled = mode.disabled = false;
      content.inert = false;
    }
  };
  dialog.oncancel = (e) => {
    if (busy || composing) e.preventDefault();
  };
  dialog.onclose = () => dialog.remove();
  document.body.append(dialog);
  paint();
  dialog.showModal();
}
