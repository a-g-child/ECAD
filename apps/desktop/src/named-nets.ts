/** Manage project net identities independently of physical conductors and drawing placements. */
import { element } from './shared/controls/ui';
import { dialogFrame } from './shared/controls/dialog-frame';
import { errorText } from './bridge/transport';

import type { Snapshot } from './bridge/types';
import { placeNetLabel, type NetAttachment } from './net-label-placement';

export function openNamedNets(
  host: HTMLElement,
  svg: SVGSVGElement,
  snapshot: Snapshot,
  view: string | null,
  place: (id: string | null, net: string | null, attachment: NetAttachment | null) => Promise<void>,
  commit: (id: string | null, name: string | null) => Promise<void>,
) {
  const dialog = element('dialog', 'settings-dialog');
  dialog.setAttribute('aria-label', 'Manage named nets');
  const form = element('form', 'settings-form');
  const choose = element('select', 'property-input');
  choose.add(new Option('New net', ''));
  for (const [id, name] of snapshot.named_nets) choose.add(new Option(name, id));
  const name = element('input', 'property-input');
  name.required = true;
  const selector = element('label', 'settings-field');
  selector.append(element('span', '', 'Net'), choose);
  const field = element('label', 'settings-field');
  field.append(element('span', '', 'Net name'), name);
  const error = element('div', 'settings-error');
  error.setAttribute('role', 'alert');
  const buttons = element('div', 'settings-actions');
  const cancel = element('button', 'plain', 'Cancel');
  cancel.type = 'button';
  cancel.onclick = () => dialog.close();
  const save = element('button', 'primary', 'Create net');
  const remove = element('button', 'plain', 'Delete net');
  remove.type = 'button';
  remove.hidden = true;
  const placement = element('label', 'settings-field');
  const instances = element('select', 'property-input');
  placement.append(element('span', '', 'Placement on this sheet'), instances);
  const placeButton = element('button', 'plain', 'Place label…');
  const clear = element('button', 'plain', 'Remove label');
  placeButton.type = clear.type = 'button';
  placement.hidden = placeButton.hidden = clear.hidden = true;
  const syncPlacement = () => {
    clear.hidden = !instances.value;
    placeButton.textContent = instances.value ? 'Reposition label…' : 'Place label…';
  };
  instances.onchange = syncPlacement;
  placeButton.onclick = () => {
    if (!view || save.disabled) return;
    dialog.close();
    placeNetLabel(svg, snapshot, view, choose.value, (attachment) =>
      place(instances.value || null, choose.value, attachment),
    );
  };
  clear.onclick = async () => {
    if (save.disabled) return;
    save.disabled = clear.disabled = true;
    try {
      await place(instances.value, null, null);
      dialog.close();
    } catch (e) {
      error.textContent = errorText(e);
    } finally {
      save.disabled = clear.disabled = false;
    }
  };
  choose.onchange = () => {
    instances.replaceChildren(new Option('New placement', ''));
    for (const l of snapshot.global_labels.filter(
      (l) => l.view === view && l.net === choose.value,
    )) {
      const a = l.attachment;
      const run =
        a.kind === 'free'
          ? null
          : snapshot.scene.find(
              (r) =>
                r.view === view &&
                (a.kind === 'wire'
                  ? r.target.kind === 'route' && r.target.id === a.route
                  : r.target.kind === 'cable' && r.target.id === a.cable),
            );
      const title =
        a.kind === 'free'
          ? `Free · ${Number(a.x) / 1000}, ${Number(a.y) / 1000} mm`
          : `${run?.label ?? 'Run'} · ${a.kind === 'core' ? (snapshot.cable_cores[a.cable]?.find(([id]) => id === a.conductor)?.[1] ?? 'Core') + ' · ' : ''}${Number(a.along) / 100}%`;
      instances.add(new Option(title, l.id));
    }
    placeButton.hidden = !choose.value;
    placeButton.disabled = !view;
    placeButton.title = view ? '' : 'Open a schematic sheet with a drawing view';
    placement.hidden = !choose.value || instances.options.length === 1;
    syncPlacement();
    name.value = choose.value ? choose.selectedOptions[0].text : '';
    save.textContent = choose.value ? 'Rename net' : 'Create net';
    remove.hidden = !choose.value;
    error.textContent = '';
    name.focus();
    name.select();
  };
  const submit = async (value: string | null) => {
    if (save.disabled) return;
    save.disabled = cancel.disabled = remove.disabled = choose.disabled = name.disabled = true;
    try {
      await commit(choose.value || null, value);
      dialog.close();
    } catch (cause) {
      error.textContent = errorText(cause);
      save.disabled = cancel.disabled = remove.disabled = choose.disabled = name.disabled = false;
    }
  };
  remove.onclick = () => void submit(null);
  form.onsubmit = (event) => {
    event.preventDefault();
    void submit(name.value);
  };
  dialog.addEventListener('cancel', (event) => {
    if (save.disabled) event.preventDefault();
  });
  buttons.append(remove, clear, placeButton, cancel, save);
  form.append(element('h2', '', 'Manage named nets'), selector, field, placement, error, buttons);
  dialogFrame(dialog, 'labels', save, cancel, form);
  dialog.append(form);
  host.append(dialog);
  dialog.addEventListener('close', () => dialog.remove(), { once: true });
  dialog.showModal();
  name.focus();
}
