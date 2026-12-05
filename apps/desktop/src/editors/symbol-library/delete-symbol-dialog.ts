import { dialogFrame } from '../../shared/controls/dialog-frame';
import { commandButton, element } from '../../shared/controls/ui';

/** Capture the named definition and default focus to the reversible choice. */
export function confirmSymbolDeletion(
  host: HTMLElement,
  name: string,
  count: number,
  accept: () => void,
) {
  const dialog = element('dialog', 'settings-dialog');
  dialog.setAttribute('aria-label', 'Delete symbol');
  const cancel = commandButton('Cancel', 'undo');
  const remove = commandButton('Delete symbol', 'delete');
  dialog.append(
    element('h2', '', 'Delete symbol?'),
    element(
      'p',
      '',
      `Permanently delete “${name}” and ${count === 1 ? 'its library revision' : 'all ' + count + ' library revisions'}? Existing drawings keep their placed symbols.`,
    ),
    element('div', 'settings-actions'),
  );
  dialogFrame(dialog, 'delete', remove, cancel);
  cancel.autofocus = true;
  cancel.onclick = () => dialog.close();
  remove.onclick = () => {
    dialog.close();
    accept();
  };
  dialog.onclose = () => dialog.remove();
  host.append(dialog);
  dialog.showModal();
}
