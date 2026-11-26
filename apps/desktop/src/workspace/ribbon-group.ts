/** Complete group dropdown with separate command execution and workspace preference controls. */
import { element, tool, icon as toolIcon } from '../shared/controls/ui';
import type { Context } from '../bridge/types';
import type { RibbonCommand, RibbonGroup } from './ribbon-definitions';
import { controlHelp } from '../shared/controls/control-help';
import { commandMenu } from './command-menu';
import { RibbonPreferences } from './ribbon-preferences';

export function customRibbonGroup(
  group: RibbonGroup,
  prefs: RibbonPreferences,
  owner: {
    control: (item: RibbonCommand, invoke?: (id: string) => void) => HTMLButtonElement;
    action: (id: string, context?: Context) => void;
    capture: () => Context;
  },
) {
  const spec = group.customization!;
  const section = element('div', 'ribbon-group ribbon-custom-group');
  section.setAttribute('role', 'group');
  section.setAttribute('aria-label', group.title);
  section.dataset.ribbonGroup = spec.key;
  const pins = element('div', 'ribbon-commands');
  const slots = group.slots ?? 4;
  const footer = element('button', 'ribbon-group-trigger', `${group.title} ▾`);
  footer.type = 'button';
  footer.setAttribute('aria-label', `${group.title} commands`);
  footer.dataset.customizableGroup = spec.key;
  section.append(pins, footer);
  const note = element('p', 'settings-note');
  note.setAttribute('role', 'status');
  const pinHelp =
    'Use the pin buttons to choose ribbon commands. Arrow buttons change their order.';
  const reset = element('button', 'plain');
  reset.type = 'button';
  reset.dataset.ribbonPreference = 'true';
  const commands = new Map(group.commands.map((c) => [c.action!, c]));
  const buttons = new Map<string, HTMLButtonElement>();
  const readers: (() => void)[] = [];
  const ordered = () => prefs.pins(spec.key, spec.defaults);
  const preference = (label: string, image: 'pin' | 'up' | 'down', run: () => void) => {
    const button = tool(label, image, run);
    button.dataset.ribbonPreference = 'true';
    controlHelp(button, 'Changes ribbon presentation only.');
    return button;
  };
  const menu = commandMenu(
    `${group.title} commands`,
    footer,
    (invoke) => {
      const rows = group.commands.map((c) => {
        const id = c.action!;
        const row = element('div', 'ribbon-menu-row');
        const run = owner.control(c, invoke);
        run.append(element('kbd', 'ribbon-shortcut'));
        run.querySelector('kbd')!.dataset.actionShortcut = 'true';
        const toggle = preference('', 'pin', () => {
          const old = ordered();
          prefs.save(spec.key, old.includes(id) ? old.filter((key) => key !== id) : [...old, id]);
        });
        const move = (offset: number) => {
          const all = ordered();
          const known = all.filter((key) => commands.has(key));
          const neighbor = known[known.indexOf(id) + offset];
          if (!neighbor) return;
          const a = all.indexOf(id),
            b = all.indexOf(neighbor);
          [all[a], all[b]] = [all[b], all[a]];
          prefs.save(spec.key, all);
        };
        const earlier = preference(`Move ${c.caption} earlier`, 'up', () => move(-1));
        const later = preference(`Move ${c.caption} later`, 'down', () => move(1));
        readers.push(() => {
          const known = ordered().filter((key) => commands.has(key));
          const index = known.indexOf(id);
          toggle.setAttribute('aria-pressed', String(index !== -1));
          toggle.setAttribute('aria-label', `${index === -1 ? 'Pin' : 'Unpin'} ${c.caption}`);
          toggle.title =
            index === -1
              ? `Pin ${c.caption} to the ribbon`
              : `Unpin ${c.caption} · position ${index + 1}`;
          toggle.setAttribute('aria-description', toggle.title);
          toggle.replaceChildren(toolIcon(index === -1 ? 'pin' : 'unpin'));
          toggle.dataset.preferenceUnavailable = String(prefs.readOnly);
          earlier.dataset.preferenceUnavailable = String(prefs.readOnly || index <= 0);
          later.dataset.preferenceUnavailable = String(
            prefs.readOnly || index < 0 || index === known.length - 1,
          );
        });
        row.append(run, toggle, earlier, later);
        return row;
      });
      reset.onclick = () => (prefs.readOnly ? prefs.resetAll() : prefs.resetGroup(spec.key));
      return [...rows, note, reset];
    },
    owner.action,
    owner.capture,
  );
  menu.dialog.classList.add('ribbon-group-menu');
  menu.dialog.addEventListener('keydown', (e) => {
    if ((e.repeat || e.isComposing) && ['Enter', ' '].includes(e.key)) e.preventDefault();
  });
  const refresh = () => {
    const saved = ordered();
    const known = saved.filter((key) => commands.has(key));
    const active = document.activeElement;
    pins.replaceChildren(
      ...known.slice(0, slots).map((id) => {
        let button = buttons.get(id);
        if (!button) {
          button = owner.control(commands.get(id)!);
          buttons.set(id, button);
        }
        return button;
      }),
    );
    if (
      active instanceof HTMLElement &&
      buttons.has(active.dataset.action ?? '') &&
      !active.isConnected
    )
      footer.focus();
    for (const read of readers) read();
    const unknown = saved.filter((key) => !commands.has(key));
    const overflow =
      known.length > slots
        ? `${known.length - slots} additional pinned command(s) remain available in this dropdown.`
        : '';
    const guidance = [pinHelp, overflow].filter(Boolean).join(' ');
    footer.title = guidance;
    footer.setAttribute('aria-description', guidance);
    const heading = menu.dialog.querySelector<HTMLElement>('.command-menu-heading')!;
    heading.title = guidance;
    heading.setAttribute('aria-description', guidance);
    // Saved-data/storage problems stay visible; routine usage guidance is a tooltip.
    note.textContent = [
      unknown.length ? `Unavailable saved pins retained: ${unknown.join(', ')}.` : '',
      prefs.issue,
    ]
      .filter(Boolean)
      .join(' ');
    reset.textContent = prefs.readOnly ? 'Reset ribbon preferences' : `Reset ${group.title} pins`;
  };
  refresh();
  return { section, open: menu.open, refresh };
}
