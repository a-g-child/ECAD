import { reportExportMenu } from './report-export-menu';
/** Native disclosures own menu focus and scrolling; registered actions own operations. */
import { element } from '../shared/controls/ui';
import { workspaceMenus } from './menu-definitions';
import { menuEntry } from './menu-entry';

export function workspaceMenuBar(bar: HTMLElement, action: (id: string) => void) {
  let composing = false;
  bar.addEventListener('compositionstart', () => {
    composing = true;
  });
  bar.addEventListener('compositionend', () => {
    composing = false;
  });
  const menus = workspaceMenus.map(([label, entries]) => {
    const details = element('details', 'menu');
    const summary = element('summary', '', label);
    const popup = element('div', 'menu-popup');
    const exports = label === 'Reports' ? reportExportMenu() : null;
    const closeOthers = () => {
      for (const menu of menus) if (menu.details !== details) menu.details.open = false;
    };
    summary.addEventListener('click', closeOthers);
    details.addEventListener('toggle', () => {
      if (details.open) closeOthers();
      else exports?.reset();
    });
    for (const [text, id] of entries) {
      const button = menuEntry(text, id);
      button.addEventListener('click', () => {
        details.open = false;
        action(id);
      });
      if (exports && id.includes('.export')) exports.add(button, text, id);
      else popup.append(button);
    }
    exports?.append(popup);
    if (label === 'View') {
      const note = element('p', 'settings-note');
      note.dataset.layoutNote = 'true';
      note.setAttribute('role', 'status');
      note.hidden = true;
      popup.append(note);
    }
    details.append(summary, popup);
    bar.append(details);
    return { details, summary, popup };
  });
  const buttons = (popup: HTMLElement) => [
    ...Array.from(popup.querySelectorAll<HTMLButtonElement>('button:not(:disabled)')).filter(
      (b) => !b.closest('[hidden]'),
    ),
  ];
  bar.addEventListener('keydown', (event) => {
    if (
      composing ||
      event.isComposing ||
      event.altKey ||
      event.ctrlKey ||
      event.metaKey ||
      event.shiftKey ||
      (event.target as Element).closest('input,textarea,select,[contenteditable="true"]')
    )
      return;
    const at = menus.findIndex(({ details }) => details.contains(event.target as Node));
    if (at < 0) return;
    const current = menus[at];
    const key = event.key;
    if (event.repeat && ['Enter', ' '].includes(key)) {
      event.preventDefault();
      event.stopPropagation();
      return;
    }
    if (!['Escape', 'ArrowDown', 'ArrowUp', 'ArrowLeft', 'ArrowRight', 'Home', 'End'].includes(key))
      return;
    if (!current.details.open && ['Home', 'End'].includes(key)) return;
    event.preventDefault();
    event.stopPropagation();
    if (key === 'Escape') {
      current.details.open = false;
      current.summary.focus({ preventScroll: true });
      return;
    }
    if (key === 'ArrowLeft' || key === 'ArrowRight') {
      const next = menus[(at + (key === 'ArrowLeft' ? -1 : 1) + menus.length) % menus.length];
      const opened = current.details.open;
      current.details.open = false;
      next.details.open = opened;
      (opened ? (buttons(next.popup)[0] ?? next.summary) : next.summary).focus();
      return;
    }
    for (const menu of menus) menu.details.open = menu === current;
    const rows = buttons(current.popup);
    const index = rows.indexOf(document.activeElement as HTMLButtonElement);
    const next =
      key === 'Home'
        ? 0
        : key === 'End'
          ? rows.length - 1
          : key === 'ArrowDown'
            ? (index + 1) % rows.length
            : index < 0
              ? rows.length - 1
              : (index - 1 + rows.length) % rows.length;
    rows[next]?.focus();
  });
  document.addEventListener('pointerdown', (event) => {
    for (const { details } of menus)
      if (!details.contains(event.target as Node)) details.open = false;
  });
  // A native pointer activation can blur the summary without focusing its
  // button. Only an actual destination outside the menu dismisses it; an empty
  // focus gap must not hide the command before pointerup/click.
  document.addEventListener('focusin', (event) => {
    for (const { details } of menus)
      if (!details.contains(event.target as Node)) details.open = false;
  });
}
