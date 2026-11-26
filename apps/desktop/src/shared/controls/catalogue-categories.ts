/** Context actions preselect a category in the library's existing guarded editor. */
import { commandButton, element } from './ui';

export function catalogueCategories(
  tree: HTMLElement,
  editor: HTMLElement,
  id: HTMLSelectElement,
  name: HTMLInputElement,
  parent: HTMLSelectElement,
  remove: HTMLButtonElement,
  label: string,
) {
  const heading = element('div', 'cable-results-heading');
  const manage = commandButton(label, 'properties', '');
  const setOpen = (open: boolean) => {
    editor.hidden = !open;
    manage.setAttribute('aria-expanded', String(open));
  };
  setOpen(false);
  manage.onclick = () => setOpen(editor.hidden);
  heading.append(element('h3', '', 'Categories'), manage);

  const menu = element('dialog', 'catalogue-category-menu');
  menu.setAttribute('aria-label', 'Category actions');
  menu.onkeydown = (e) => {
    if (e.key === 'Escape') e.stopPropagation();
  };
  menu.onclick = (e) => {
    if (e.target === menu) menu.close();
  };
  const show = (event: MouseEvent | KeyboardEvent) => {
    const node =
      event.target instanceof Element
        ? event.target.closest<HTMLElement>('[data-library-category]')
        : null;
    if (!node || !tree.contains(node)) return;
    event.preventDefault();
    event.stopPropagation();
    const category = node.dataset.libraryCategory!;
    menu.replaceChildren();
    const action = (title: string, target: string, run: () => void) => {
      const button = element('button', 'plain', title);
      button.disabled = id.disabled;
      button.onclick = () => {
        menu.close();
        if (id.disabled || (target && !Array.from(id.options).some((o) => o.value === target)))
          return;
        id.value = target;
        id.dispatchEvent(new Event('change'));
        run();
      };
      menu.append(button);
    };
    const edit = (field: HTMLElement) => {
      setOpen(true);
      field.focus();
      if (field === name) name.select();
    };
    action(category ? 'New subcategory' : 'New category', '', () => {
      parent.value = category;
      edit(name);
    });
    if (category) {
      action('Rename category', category, () => edit(name));
      action('Move category', category, () => edit(parent));
      action('Remove empty category', category, () => remove.click());
    }
    menu.showModal();
    const rect = node.getBoundingClientRect();
    const x = event instanceof MouseEvent ? event.clientX : rect.left;
    const y = event instanceof MouseEvent ? event.clientY : rect.bottom;
    menu.style.left = Math.max(0, Math.min(x, innerWidth - menu.offsetWidth)) + 'px';
    menu.style.top = Math.max(0, Math.min(y, innerHeight - menu.offsetHeight)) + 'px';
  };
  tree.addEventListener('contextmenu', show);
  tree.addEventListener('keydown', (e) => {
    if (e.key === 'ContextMenu' || (e.shiftKey && e.key === 'F10')) show(e);
  });
  heading.append(menu);
  return heading;
}
