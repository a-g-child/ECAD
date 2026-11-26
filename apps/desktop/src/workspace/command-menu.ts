/** Bounded command dialog with captured targets, native focus trapping and explicit dismissal. */
import { element } from '../shared/controls/ui';
import type { Context } from '../bridge/types';
let serial = 0;
export function commandMenu(
  label: string,
  trigger: HTMLButtonElement,
  controls: (invoke: (id: string) => void) => HTMLElement[],
  action: (id: string, captured?: Context) => void,
  capture: () => Context,
) {
  const dialog = element('dialog', 'command-menu');
  dialog.dataset.focus = 'workspace';
  dialog.id = `command-menu-${++serial}`;
  trigger.dataset.commandMenu = dialog.id;
  trigger.setAttribute('aria-controls', dialog.id);
  dialog.setAttribute('aria-label', label);
  let captured: Context | undefined;
  const dismiss = () => {
    dialog.close();
    trigger.focus({ preventScroll: true });
  };
  const heading = element('strong', 'command-menu-heading', label);
  const close = element('button', 'plain', 'Close menu');
  close.type = 'button';
  close.addEventListener('click', dismiss);
  dialog.append(
    heading,
    ...controls((id) => {
      const original = captured;
      dismiss();
      action(id, original);
    }),
    close,
  );
  dialog.addEventListener('cancel', (event) => {
    event.preventDefault();
    dismiss();
  });
  dialog.addEventListener('click', (event) => {
    const box = dialog.getBoundingClientRect();
    if (
      event.target === dialog &&
      (event.clientX < box.left ||
        event.clientX > box.right ||
        event.clientY < box.top ||
        event.clientY > box.bottom)
    )
      dismiss();
  });
  trigger.setAttribute('aria-haspopup', 'dialog');
  const open = () => {
    if (dialog.open) return;
    captured = structuredClone(capture());
    dialog.showModal();
    const box = trigger.getBoundingClientRect();
    dialog.style.left = `${Math.max(8, Math.min(box.left, innerWidth - dialog.offsetWidth - 8))}px`;
    dialog.style.top = `${Math.max(8, Math.min(box.bottom + 4, innerHeight - dialog.offsetHeight - 8))}px`;
    (dialog.querySelector<HTMLButtonElement>('button:not(:disabled)') ?? close).focus();
  };
  trigger.addEventListener('click', open);
  document.body.append(dialog);
  return { dialog, open };
}
