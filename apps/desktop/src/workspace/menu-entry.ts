/** Menu presentation reuses ribbon glyphs and registry-owned shortcut projections. */
import { element, icon } from '../shared/controls/ui';
import type { IconName } from '../shared/controls/icons';
import { ribbonDefinitions, type RibbonCommand } from './ribbon-definitions';

const glyphs = new Map<string, IconName>();
const collect = (commands: RibbonCommand[]) => {
  for (const command of commands) {
    if (command.action) glyphs.set(command.action, command.icon);
    if (command.menu) collect(command.menu);
  }
};
for (const ribbon of ribbonDefinitions) {
  for (const group of ribbon.groups) collect(group.commands);
  collect(ribbon.management ?? []);
}
const workspaceGlyphs: Record<string, IconName> = {
  'document.new': 'document',
  'document.open': 'open',
  'document.save': 'save',
  'document.undo': 'undo',
  'document.redo': 'redo',
  'document.metadata.edit': 'properties',
  'drawing.sheet.new_schematic': 'sheet',
  'drawing.folder.new': 'folder',
  'drawing.folder.remove': 'delete',
  'drawing.sheet.folder': 'folder',
  'drawing.sheet.duplicate': 'duplicate',
  'drawing.sheet.paste': 'add',
  'drawing.sheet.delete': 'delete',
  'drawing.sheet.copy': 'duplicate',
  'drawing.sheets.edit': 'properties',
  'drawing.sheet.new_cover': 'sheet',
  'drawing.sheet.new_list': 'table',
  'workspace.profiles': 'labels',
  'workspace.appearance': 'appearance',
  'workspace.editor.activate': 'document',
  'workspace.editor.close': 'close',
  'workspace.editor.next': 'chevronRight',
  'workspace.editor.previous': 'chevronLeft',
  'workspace.editor.move_left': 'chevronLeft',
  'workspace.editor.move_right': 'chevronRight',
  'workspace.panes.explorer': 'layout',
  'workspace.panes.properties': 'layout',
  'workspace.layout.drafting': 'layout',
  'workspace.layout.inspecting': 'layout',
  'workspace.layout.reset': 'undo',
  'workspace.explorer.pages': 'sheet',
  'workspace.explorer.electrical': 'hierarchy',
  'workspace.ribbon.customize': 'pin',
  'workspace.palette': 'search',
  'symbol.open': 'symbols',
  'drawing.selection.other': 'select',
  'selection.find_in_explorer': 'hierarchy',
  'selection.locate_on_drawing': 'search',
};

export function menuEntry(label: string, action: string): HTMLButtonElement {
  const button = element('button', 'menu-entry');
  button.type = 'button';
  button.dataset.action = action;
  button.setAttribute('aria-label', label);
  const glyph = Object.hasOwn(workspaceGlyphs, action)
    ? workspaceGlyphs[action]
    : (glyphs.get(action) ?? 'object');
  const shortcut = element('kbd', 'menu-shortcut');
  shortcut.dataset.actionShortcut = '';
  shortcut.setAttribute('aria-hidden', 'true');
  const check = element('span', 'menu-check', '✓');
  check.setAttribute('aria-hidden', 'true');
  button.append(icon(glyph), element('span', 'menu-label', label), shortcut, check);
  return button;
}
