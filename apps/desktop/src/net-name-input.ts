/** Compact editable combobox for creating a name or completing an existing project net. */
import { element } from './shared/controls/ui';

export function netNameInput(names: string[], submit: (name: string) => void) {
  const root = element('div', 'net-name-control');
  const input = element('input', 'property-input');
  input.placeholder = 'Net name';
  input.setAttribute('aria-label', 'Net name');
  input.setAttribute('role', 'combobox');
  input.setAttribute('aria-autocomplete', 'list');
  const browse = element('button', 'plain', '▾');
  browse.type = 'button';
  browse.setAttribute('aria-label', 'Browse project nets');
  const list = element('div', 'net-name-options');
  list.id = 'placement-net-options';
  list.setAttribute('role', 'listbox');
  list.setAttribute('aria-label', 'Project nets');
  input.setAttribute('aria-controls', list.id);
  root.append(input, browse, list);
  const ordered = [...names].sort((a, b) => a.localeCompare(b));
  let matches: string[] = [],
    active = 0,
    shiftAlone = false;
  const collapse = () => {
    list.hidden = true;
    input.setAttribute('aria-expanded', 'false');
    input.removeAttribute('aria-activedescendant');
  };
  function select(index: number) {
    input.value = matches[index];
    input.dispatchEvent(new Event('input'));
    collapse();
    input.focus();
  }
  function highlight(index: number) {
    active = (index + matches.length) % matches.length;
    Array.from(list.children).forEach((row, i) =>
      row.setAttribute('aria-selected', String(i === active)),
    );
    const row = list.children[active];
    if (row) {
      input.setAttribute('aria-activedescendant', row.id);
      row.scrollIntoView({ block: 'nearest' });
    }
  }
  function show(all: boolean) {
    const prefix = input.value.trim().toLowerCase();
    matches = all ? ordered : ordered.filter((n) => n.toLowerCase().startsWith(prefix));
    list.replaceChildren(
      ...matches.map((name, i) => {
        const option = element('div', '', name);
        option.setAttribute('role', 'option');
        option.id = list.id + '-' + i;
        option.onpointerdown = (e) => e.preventDefault();
        option.onclick = () => select(i);
        return option;
      }),
    );
    if (!matches.length) {
      collapse();
      return;
    }
    list.hidden = false;
    input.setAttribute('aria-expanded', 'true');
    highlight(0);
  }
  collapse();
  input.oninput = () => show(false);
  browse.onclick = () => {
    input.focus();
    show(true);
  };
  input.onkeydown = (e) => {
    if (e.isComposing) return;
    if (e.key === 'Shift') {
      if (!e.repeat) shiftAlone = true;
      return;
    }
    shiftAlone = false;
    if (e.key === 'Tab' && !e.shiftKey && !list.hidden) {
      e.preventDefault();
      select(active);
    } else if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
      e.preventDefault();
      if (list.hidden) show(!input.value);
      else highlight(active + (e.key === 'ArrowDown' ? 1 : -1));
    } else if (e.key === 'Enter') {
      e.preventDefault();
      if (input.value.trim()) submit(input.value.trim());
    }
  };
  input.onkeyup = (e) => {
    if (e.key === 'Shift' && shiftAlone && !e.isComposing) {
      shiftAlone = false;
      if (list.hidden) show(false);
      else highlight(active + 1);
    }
  };
  input.onblur = () => {
    shiftAlone = false;
  };
  return { root, input, browse };
}
