/** Choose an existing document-local folder or create a path when filing a sheet. */
import { dialogFrame } from './shared/controls/dialog-frame';
import type { SheetRow, Snapshot } from './bridge/types';
import { errorText } from './bridge/transport';
import { element } from './shared/controls/ui';

export function openSheetFolder(
  host: HTMLElement,
  target: SheetRow | { document: string; path: string },
  snapshot: Snapshot,
  move: (path: string) => Promise<void>,
) {
  const dialog = element('dialog', 'settings-dialog');
  const form = element('form', 'settings-form');
  const sheet = 'id' in target ? target : null;
  const title = element('h2', '', sheet ? 'Move to folder' : 'New folder');
  dialog.setAttribute('aria-label', title.textContent!);
  const label = element('label', 'settings-field');
  const input = element('input', 'property-input');
  const paths = new Set<string>();
  const document = snapshot.drawing_documents.find((d) => d.id === target.document);
  for (const folder of [
    ...(document?.folders ?? []),
    ...snapshot.sheets
      .filter((s) => s.document === target.document && s.folder)
      .map((s) => s.folder),
  ]) {
    let path = '';
    for (const name of folder.split('/')) {
      path = path ? path + '/' + name : name;
      paths.add(path);
    }
  }
  const suggestions = element('datalist');
  suggestions.id = 'page-tree-folder-options';
  for (const path of [...paths].sort()) {
    const option = element('option');
    option.value = path;
    suggestions.append(option);
  }
  input.setAttribute('list', suggestions.id);
  const parent = 'path' in target ? target.path : '';
  input.value = sheet?.folder ?? '';
  input.required = !sheet;
  if (!sheet) input.removeAttribute('list');
  input.placeholder = 'e.g. Controls/Power';
  label.append(element('span', '', sheet ? 'Folder' : 'Folder name'), input);
  const error = element('div', 'settings-error');
  error.setAttribute('role', 'alert');
  const actions = element('div', 'settings-actions');
  const cancel = element('button', 'plain', 'Cancel');
  cancel.type = 'button';
  cancel.onclick = () => dialog.close();
  const apply = element('button', 'primary', sheet ? 'Move sheet' : 'Create folder');
  actions.append(cancel, apply);
  form.append(
    title,
    element(
      'p',
      '',
      sheet
        ? sheet.number + ' · ' + sheet.title
        : [document?.title, parent].filter(Boolean).join(' / '),
    ),
    label,
    suggestions,
    element(
      'p',
      'settings-note',
      sheet
        ? 'Choose or type a folder. Use / for subfolders, or clear the field to move to the top level.'
        : 'Use / to create nested folders.',
    ),
    error,
    actions,
  );
  form.onsubmit = async (event) => {
    event.preventDefault();
    if (apply.disabled) return;
    apply.disabled = true;
    try {
      await move(parent ? parent + '/' + input.value.trim() : input.value.trim());
      dialog.close();
    } catch (cause) {
      error.textContent = errorText(cause);
      apply.disabled = false;
    }
  };
  dialogFrame(dialog, 'folder', apply, cancel, form);
  dialog.append(form);
  host.append(dialog);
  dialog.addEventListener('close', () => dialog.remove(), { once: true });
  dialog.showModal();
  input.focus();
  input.select();
}
