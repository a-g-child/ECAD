/** Direct properties and dragging for one captured global label. */
import { element } from './shared/controls/ui';
import type { Shell } from './workspace/shell';
import { errorText } from './bridge/transport';
import type { Snapshot } from './bridge/types';
import {
  labelGridPoint,
  placeNetLabel,
  type NetAttachment,
  type PlacedNetLabel,
} from './net-label-placement';

export function inspectGlobalLabel(
  shell: Shell,
  snapshot: Snapshot,
  label: PlacedNetLabel,
  commit: (name: string | null, attachment: NetAttachment | null) => Promise<void>,
) {
  const form = element('form', 'global-label-properties');
  form.setAttribute('aria-label', 'Global label properties');
  const field = element('label', 'settings-field');
  const name = element('input', 'property-input');
  name.value = new Map(snapshot.named_nets).get(label.net)!;
  name.required = true;
  const options = element('datalist');
  options.id = 'inspector-net-names';
  for (const [, value] of snapshot.named_nets) options.append(new Option(value));
  name.setAttribute('list', options.id);
  field.append(element('span', '', 'Net name'), name);
  const a = label.attachment;
  const run = snapshot.scene.find(
    (r) =>
      r.view === label.view &&
      ((a.kind === 'wire' && r.target.kind === 'route' && r.target.id === a.route) ||
        ((a.kind === 'core' || a.kind === 'cable') &&
          r.target.kind === 'cable' &&
          r.target.id === a.cable)),
  );
  const caption =
    a.kind === 'free'
      ? `Free label · ${Number(a.x) / 1000}, ${Number(a.y) / 1000} mm`
      : [
          run?.label,
          a.kind === 'core'
            ? snapshot.cable_cores[a.cable]?.find(([id]) => id === a.conductor)?.[1]
            : null,
          `${Number(a.along) / 100}% along run`,
        ]
          .filter(Boolean)
          .join(' · ');
  const connection = element('label', 'settings-field');
  const cores = element('select', 'property-input');
  let attachment = a;
  if (a.kind === 'core' || a.kind === 'cable') {
    cores.add(new Option('Whole cable reference', ''));
    for (const [id, name] of snapshot.cable_cores[a.cable] ?? []) cores.add(new Option(name, id));
    cores.value = a.kind === 'core' ? a.conductor : '';
    cores.onchange = () => {
      attachment = cores.value
        ? { kind: 'core', cable: a.cable, along: a.along, conductor: cores.value }
        : { kind: 'cable', cable: a.cable, along: a.along };
    };
    connection.append(element('span', '', 'Cable connection'), cores);
  }
  const error = element('div', 'settings-error');
  error.setAttribute('role', 'alert');
  const footer = element('div', 'settings-actions'),
    save = element('button', 'primary', 'Apply'),
    reposition = element('button', 'plain', 'Move / connect…'),
    remove = element('button', 'plain', 'Remove label');
  reposition.type = remove.type = 'button';
  reposition.onclick = () => {
    if (form.reportValidity())
      placeNetLabel(shell.svg, snapshot, label.view, label.net, (a) => commit(name.value, a));
  };
  let working = false;
  const submit = async (removeLabel: boolean) => {
    if (working) return;
    working = true;
    try {
      await commit(removeLabel ? null : name.value, removeLabel ? null : attachment);
    } catch (e) {
      error.textContent = errorText(e);
    } finally {
      working = false;
    }
  };
  name.onkeydown = (event) => {
    if (event.isComposing || !['Enter', 'Escape'].includes(event.key)) return;
    event.preventDefault();
    event.stopPropagation();
    if (event.key === 'Enter') form.requestSubmit(save);
    else {
      name.value = new Map(snapshot.named_nets).get(label.net)!;
      error.textContent = '';
      shell.canvas.focus();
    }
  };
  remove.onclick = () => void submit(true);
  form.onsubmit = (e) => {
    e.preventDefault();
    void submit(false);
  };
  footer.append(reposition, remove, save);
  form.append(
    field,
    options,
    element('p', 'inspector-note', caption),
    ...(connection.childElementCount ? [connection] : []),
    error,
    footer,
  );
  shell.inspector.classList.remove('text-inspector');
  shell.inspector.dataset.inspectedObject = 'global_label:' + label.id;
  shell.inspectorCount.textContent = '1 SELECTED';
  shell.surfaces.inspectorTitle('sheet', 'Global label properties');
  shell.inspector.replaceChildren(form);
  return name;
}

export function bindLabel(
  group: SVGGElement,
  label: PlacedNetLabel,
  name: string,
  select: (label: PlacedNetLabel, event?: PointerEvent, rename?: boolean) => void,
  enabled: () => boolean,
) {
  group.dataset.globalLabel = label.id;
  if (label.attachment.kind === 'free') group.dataset.freeLabel = '';
  group.style.pointerEvents = 'visiblePainted';
  group.style.cursor = 'grab';
  group.setAttribute('tabindex', '0');
  group.setAttribute('role', 'button');
  group.setAttribute(
    'aria-description',
    label.attachment.kind === 'free'
      ? 'Open connection point'
      : 'Attached to ' + label.attachment.kind,
  );
  group.setAttribute('aria-label', `Global label ${name}`);
  group.ondblclick = (e) => {
    if (!enabled() || e.button !== 0) return;
    e.stopPropagation();
    e.preventDefault();
    select(label, undefined, true);
  };
  group.onkeydown = (e) => {
    if (enabled() && ['Enter', ' '].includes(e.key)) {
      e.preventDefault();
      e.stopPropagation();
      select(label);
    }
  };
  group.onpointerdown = (e) => {
    if (e.button !== 0 || !enabled()) return;
    e.stopPropagation();
    e.preventDefault();
    const matrix = group.ownerSVGElement?.getScreenCTM();
    if (!matrix) return;
    group.setPointerCapture(e.pointerId);
    const original = group.getAttribute('transform')!;
    let dragged = false;
    group.onpointermove = (p) => {
      if (p.pointerId !== e.pointerId) return;
      if (!dragged && Math.hypot(p.clientX - e.clientX, p.clientY - e.clientY) < 4) return;
      dragged = true;
      const world = labelGridPoint(group.ownerSVGElement!, p);
      if (world) group.setAttribute('transform', `translate(${world.join(' ')})`);
    };
    const reset = () => {
      group.onpointerup =
        group.onpointermove =
        group.onlostpointercapture =
        group.onpointercancel =
          null;
      group.setAttribute('transform', original);
      if (group.hasPointerCapture(e.pointerId)) group.releasePointerCapture(e.pointerId);
    };
    group.onpointercancel = group.onlostpointercapture = reset;
    group.onpointerup = (p) => {
      if (p.pointerId !== e.pointerId) return;
      p.stopPropagation();
      reset();
      if (enabled()) select(label, dragged ? p : undefined);
    };
  };
}
