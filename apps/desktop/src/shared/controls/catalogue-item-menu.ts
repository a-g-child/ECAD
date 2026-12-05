import { element } from './ui';

/** Connect one catalogue entry to the browser's shared revision commands. */
export type BindCatalogueMenu<T> = (entry: HTMLElement, row: T) => void;

export function catalogueItemMenu<T>(
  label: string,
  select: (row: T) => boolean,
  commands: () => HTMLButtonElement[],
) {
  const { menu, show } = objectActionMenu(label);
  const bind: BindCatalogueMenu<T> = (entry, row) => {
    const open = (event: MouseEvent | KeyboardEvent) => {
      event.preventDefault();
      event.stopPropagation();
      const bounds = entry.getBoundingClientRect();
      // Tree selection repaints its nodes and restores the focused tree identity.
      (entry.querySelector<HTMLElement>('[data-result-key]') ?? entry).focus({
        preventScroll: true,
      });
      if (!select(row)) return;
      menu.replaceChildren();
      for (const command of commands().filter((button) => !button.hidden)) {
        const item = element('button', 'plain', command.getAttribute('aria-label')!);
        item.disabled = command.disabled;
        item.onclick = () => {
          menu.close();
          command.click();
        };
        menu.append(item);
      }
      show(event, bounds);
    };
    entry.addEventListener('contextmenu', open);
    entry.addEventListener('keydown', (event) => {
      if (
        !event.isComposing &&
        (event.key === 'ContextMenu' || (event.shiftKey && event.key === 'F10'))
      )
        open(event);
    });
  };
  return { menu, bind };
}

/** Shared keyboard navigation, dismissal and viewport placement for object commands. */
export function objectActionMenu(label: string) {
  const menu = element('dialog', 'catalogue-category-menu');
  menu.setAttribute('aria-label', label);
  menu.onclick = (event) => {
    if (event.target === menu) menu.close();
  };
  menu.onkeydown = (event) => {
    if (event.key === 'Escape') event.stopPropagation();
    const items = [...menu.querySelectorAll<HTMLButtonElement>('button:enabled')];
    const index = items.indexOf(document.activeElement as HTMLButtonElement);
    const next = { ArrowDown: index + 1, ArrowUp: index - 1, Home: 0, End: items.length - 1 }[
      event.key
    ];
    if (next !== undefined && items.length) {
      event.preventDefault();
      items[(next + items.length) % items.length].focus();
    }
  };
  function show(event: MouseEvent | KeyboardEvent, bounds: DOMRect) {
    menu.showModal();
    const x = event instanceof MouseEvent ? event.clientX : bounds.left;
    const y = event instanceof MouseEvent ? event.clientY : bounds.bottom;
    menu.style.left = Math.max(0, Math.min(x, innerWidth - menu.offsetWidth)) + 'px';
    menu.style.top = Math.max(0, Math.min(y, innerHeight - menu.offsetHeight)) + 'px';
  }
  return { menu, show };
}
