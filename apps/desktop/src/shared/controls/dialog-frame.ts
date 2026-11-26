/** Standard review framing retains the original controls, listeners and captured proposal. */
import { element, icon } from './ui';
import type { IconName } from './icons';

export function dialogFrame(
  dialog: HTMLDialogElement,
  glyph: IconName,
  primary: HTMLButtonElement,
  cancel: HTMLButtonElement,
  form?: HTMLFormElement,
) {
  const root = form ?? dialog;
  const title = root.querySelector(':scope > h2');
  const actions = root.querySelector<HTMLElement>(':scope > .settings-actions');
  if (!title || !actions) throw new Error('Review dialogs require a title and action footer');
  const header = element('header', 'settings-header');
  const body = element('div', 'review-dialog-body');
  const feedback = root.querySelector<HTMLElement>(':scope > .settings-error');
  const children = [...root.children].filter(
    (node) => node !== title && node !== actions && node !== feedback,
  );
  header.append(icon(glyph), title);
  body.append(...children);
  actions.classList.add('settings-footer');
  if (cancel.classList.contains('view-close')) header.append(cancel);
  else actions.prepend(cancel);
  actions.append(primary);
  primary.classList.remove('plain');
  primary.classList.add('primary');
  dialog.classList.add('review-dialog');
  form?.classList.add('dialog-form');
  root.replaceChildren(header, body, ...(feedback ? [feedback] : []), actions);
}
