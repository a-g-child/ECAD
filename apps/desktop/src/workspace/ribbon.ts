import { customRibbonGroup } from './ribbon-group';
import { RibbonPreferences } from './ribbon-preferences';
/** Compact command groups keep editor dimensions stable; actions remain registry-owned. */
import { element, tool } from '../shared/controls/ui';
import type { Context } from '../bridge/types';
import { ribbonDefinitions as definitions, type RibbonCommand } from './ribbon-definitions';
import { commandMenu } from './command-menu';
export function createQuickAccess(action: (id: string) => void) {
  const quick = element('div', 'quick-access');
  quick.setAttribute('role', 'toolbar');
  quick.setAttribute('aria-label', 'Quick access');
  for (const [label, name, id] of [
    ['Open project', 'open', 'document.open'],
    ['Save project', 'save', 'document.save'],
    ['Undo', 'undo', 'document.undo'],
    ['Redo', 'redo', 'document.redo'],
  ] as const) {
    const button = tool(label, name, () => action(id));
    button.dataset.action = id;
    quick.append(button);
  }
  return quick;
}
export function commandSearchButton(action: (id: string) => void) {
  const search = tool('Search commands', 'search', () => action('workspace.palette'));
  search.classList.add('header-search');
  search.dataset.action = 'workspace.palette';
  const shortcut = element('kbd');
  shortcut.dataset.actionShortcut = 'true';
  search.append(element('span', '', 'Search commands'), shortcut);
  return search;
}
export function createRibbon(
  action: (id: string, captured?: Context) => void,
  select: () => void,
  capture: () => Context,
  changed: () => void = () => {},
) {
  const root = element('section', 'ribbon');
  root.setAttribute('aria-label', 'Tool ribbons');
  root.dataset.focus = 'workspace';
  const tabs = element('div', 'ribbon-tabs');
  const tabList = element('div', 'ribbon-tablist');
  tabList.setAttribute('role', 'tablist');
  tabList.setAttribute('aria-label', 'Tool ribbons');
  const body = element('div', 'ribbon-body');
  const buttons: HTMLButtonElement[] = [];
  const panels: HTMLElement[] = [];
  const customGroups = new Map<string, ReturnType<typeof customRibbonGroup>>();
  const preferences = new RibbonPreferences(() => {
    for (const group of customGroups.values()) group.refresh();
    changed();
  });
  let templateContext = false;
  let symbolContext = false;
  const indexOf = (id: string) => definitions.findIndex((definition) => definition.id === id);
  let drawingRibbon = 'drawing';
  function activate(index: number, focus = false) {
    if (definitions[index].id === 'template' && !templateContext) return;
    if (definitions[index].id === 'symbol' && !symbolContext) return;
    buttons.forEach((button, i) => {
      const active = i === index;
      button.setAttribute('aria-selected', String(active));
      button.tabIndex = active ? 0 : -1;
      panels[i].hidden = !active;
    });
    root.dataset.ribbon = definitions[index].id;
    if (!templateContext && !symbolContext) drawingRibbon = definitions[index].id;
    if (focus) buttons[index].focus();
  }
  function control(item: RibbonCommand, invoke: (id: string) => void = action) {
    const button = tool(item.label, item.icon, () => {
      if (item.action) invoke(item.action);
      else if (item.select) select();
    });
    button.classList.add('ribbon-command');
    button.append(element('span', 'ribbon-caption', item.caption));
    if (item.action) button.dataset.action = item.action;
    if (item.shortcutLabel) button.dataset.shortcutLabel = 'true';
    if (item.select) {
      button.dataset.tool = 'select';
      button.classList.add('active');
    }
    if (item.menu)
      commandMenu(
        item.label,
        button,
        (run) => item.menu!.map((entry) => control(entry, run)),
        action,
        capture,
      );
    return button;
  }
  definitions.forEach((definition, index) => {
    const tab = element('button', 'ribbon-tab', definition.label);
    tab.type = 'button';
    tab.hidden = definition.id === 'template' || definition.id === 'symbol';
    tab.id = `ribbon-tab-${definition.id}`;
    tab.setAttribute('role', 'tab');
    tab.setAttribute('aria-controls', `ribbon-panel-${definition.id}`);
    tab.addEventListener('click', () => {
      activate(index);
      if (body.hidden) action('workspace.layout.ribbon');
    });
    tab.addEventListener('keydown', (event) => {
      let next: number | undefined;
      const visible = definitions.map((_, i) => i).filter((i) => !buttons[i].hidden);
      const current = visible.indexOf(index);
      if (event.key === 'ArrowRight') next = visible[(current + 1) % visible.length];
      if (event.key === 'ArrowLeft')
        next = visible[(current + visible.length - 1) % visible.length];
      if (event.key === 'Home') next = 0;
      if (event.key === 'End') next = visible[visible.length - 1];
      if (next !== undefined) {
        event.preventDefault();
        activate(next, true);
      }
    });
    const panel = element('div', 'ribbon-panel');
    panel.id = `ribbon-panel-${definition.id}`;
    panel.dataset.ribbon = definition.id;
    panel.setAttribute('role', 'tabpanel');
    panel.setAttribute('aria-labelledby', tab.id);
    for (const group of definition.groups) {
      if (group.customization) {
        const custom = customRibbonGroup(group, preferences, { control, action, capture });
        customGroups.set(group.customization.key, custom);
        panel.append(custom.section);
        continue;
      }
      const section = element('div', 'ribbon-group');
      section.setAttribute('role', 'group');
      section.setAttribute('aria-label', group.title);
      const commands = element('div', 'ribbon-commands');
      commands.append(...group.commands.map((item) => control(item)));
      section.append(commands, element('div', 'ribbon-group-title', group.title));
      panel.append(section);
    }
    if (definition.management) {
      const trigger = element('button', 'plain', 'More…');
      trigger.type = 'button';
      trigger.setAttribute('aria-label', `${definition.label} actions`);
      trigger.classList.add('ribbon-management');
      trigger.disabled = true;
      commandMenu(
        `${definition.label} actions`,
        trigger,
        (run) => definition.management!.map((entry) => control(entry, run)),
        action,
        capture,
      );
      panel.append(trigger);
    }
    if (definition.id === 'library') {
      const note = element(
        'p',
        'ribbon-note',
        'For project device and cable part assignments, use Electrical → Parts.',
      );
      note.id = 'ribbon-library-note';
      panel.append(note);
      panel.setAttribute('aria-describedby', note.id);
    }
    buttons.push(tab);
    panels.push(panel);
    tabList.append(tab);
    body.append(panel);
  });
  body.id = 'ribbon-command-body';
  const toggle = tool('Toggle command ribbon', 'up', () => action('workspace.layout.ribbon'));
  toggle.classList.add('ribbon-toggle');
  toggle.dataset.action = 'workspace.layout.ribbon';
  toggle.setAttribute('aria-controls', body.id);
  tabs.append(tabList, toggle);
  root.append(tabs, body);
  activate(indexOf('drawing'));
  return Object.assign(root, {
    setCollapsed(collapsed: boolean) {
      body.hidden = collapsed;
      toggle.setAttribute('aria-expanded', String(!collapsed));
    },
    customize() {
      if (templateContext || symbolContext) return;
      activate(indexOf('drawing'));
      customGroups.get('drawing.arrange')?.open();
    },
    showSymbol() {
      if (symbolContext) activate(indexOf('symbol'));
    },
    setSymbolContext(enabled: boolean) {
      if (symbolContext === enabled) return;
      symbolContext = enabled;
      buttons[indexOf('symbol')].hidden = !enabled;
      activate(indexOf(enabled ? 'symbol' : templateContext ? 'template' : drawingRibbon));
    },
    setTemplateContext(enabled: boolean) {
      if (templateContext === enabled) return;
      templateContext = enabled;
      buttons[indexOf('template')].hidden = !enabled;
      activate(indexOf(symbolContext ? 'symbol' : enabled ? 'template' : drawingRibbon));
    },
  });
}
