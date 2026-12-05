/** Native close and Quit share a modal review over the current workspace. */
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { errorText } from '../bridge/transport';
import { element } from '../shared/controls/ui';

export async function listenForProjectClose(parent: HTMLElement) {
  const dialog = element('dialog', 'settings-dialog');
  dialog.setAttribute('aria-label', 'Close ŒCAD');
  const heading = element('h2');
  const message = element('p');
  const error = element('p', 'settings-error');
  error.setAttribute('role', 'alert');
  const actions = element('div', 'settings-actions');
  const cancel = element('button', 'plain', 'Cancel');
  const discard = element('button', 'plain', 'Discard and close');
  const save = element('button', 'primary', 'Save and close');
  actions.append(cancel, discard, save);
  const content = element('div', 'settings-form');
  content.append(heading, message, error, actions);
  dialog.append(content);
  parent.append(dialog);
  let revision = '';
  let pending = false;
  cancel.onclick = () => dialog.close();
  dialog.addEventListener('cancel', (event) => {
    if (pending) event.preventDefault();
  });
  const confirm = async (saveProject: boolean) => {
    if (pending) return;
    pending = true;
    save.disabled = discard.disabled = cancel.disabled = true;
    error.textContent = '';
    try {
      const accepted = await invoke<boolean>('confirm_project_close', {
        revision,
        save: saveProject,
      });
      if (!accepted) error.textContent = 'Save cancelled. The project is still open.';
    } catch (e) {
      error.textContent = errorText(e);
    } finally {
      pending = false;
      save.disabled = discard.disabled = cancel.disabled = false;
    }
  };
  save.onclick = () => void confirm(true);
  discard.onclick = () => void confirm(false);
  await listen<{ revision: string; blocker: string | null }>('ecad:review-close', ({ payload }) => {
    revision = payload.revision;
    heading.textContent = payload.blocker
      ? 'Finish editing before closing'
      : 'Save project before closing?';
    message.textContent =
      payload.blocker ?? 'The project has unsaved changes. Discarding them will close ŒCAD.';
    save.hidden = discard.hidden = !!payload.blocker;
    cancel.textContent = payload.blocker ? 'Return to editing' : 'Cancel';
    error.textContent = '';
    if (!dialog.open) dialog.showModal();
    if (!pending) cancel.focus();
  });
}
