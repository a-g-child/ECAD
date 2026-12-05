import { workspaceMenuBar } from './workspace-menu';
import { sheetGridContext } from '../shared/drawing/grid';
import { GridControl } from './grid-control';
/** The shell owns every pane boundary. Content scrolls inside its own grid cell. */
import { EditorSurfaces } from './editor-surfaces';
import { WorkspacePanes } from './workspace-panes';
import { closeButton, element, tool } from '../shared/controls/ui';
import { native } from '../bridge/transport';
import { commandSearchButton, createQuickAccess, createRibbon } from './ribbon';
import type { Context } from '../bridge/types';
export function createShell(
  action: (id: string, captured?: Context) => void,
  capture: () => Context,
  changed: () => void = () => {},
) {
  const app = document.querySelector<HTMLDivElement>('#app')!;
  const menu = element('header', 'menubar');
  menu.dataset.focus = 'workspace';
  const brand = element('div', 'brand');
  const mark = element('img');
  mark.src = '/ecad-mark.png';
  mark.alt = '';
  mark.width = mark.height = 24;
  brand.append(mark, element('strong', '', 'ŒCAD'));
  menu.append(brand, createQuickAccess(action));
  workspaceMenuBar(menu, action);
  const title = element('div', 'document-title');
  const preferences = tool('Preferences', 'settings', () => action('workspace.appearance'));
  preferences.dataset.action = 'workspace.appearance';
  menu.append(title, commandSearchButton(action), preferences);
  if (native && /Mac/.test(navigator.platform)) {
    menu.classList.add('mac-titlebar');
    menu.dataset.tauriDragRegion = '';
    title.dataset.tauriDragRegion = '';
  }
  const ribbon = createRibbon(action, () => surfaces.focus(), capture, changed);
  const workspace = element('main', 'workspace');
  const panes = new WorkspacePanes(workspace, action, (collapsed) => {
    app.dataset.ribbonCollapsed = String(collapsed);
    ribbon.setCollapsed(collapsed);
  });
  const explorerModes = element('div', 'explorer-modes');
  explorerModes.setAttribute('role', 'group');
  explorerModes.setAttribute('aria-label', 'Explorer mode');
  const tree = element('nav', 'tree editor-tree');
  const center = element('section', 'drawing-pane');
  const tabs = element('div', 'drawing-tabs');
  const editorTabs = element('div', 'editor-tabs');
  tabs.append(editorTabs);
  const navigation = element('div', 'editor-content');
  navigation.append(tree);
  const canvas = element('div', 'canvas editor-canvas');
  canvas.tabIndex = 0;
  canvas.dataset.focus = 'canvas';
  canvas.setAttribute('aria-label', 'Drawing canvas');
  const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
  svg.classList.add('drawing', 'visual-drawing', 'drawing-sheet-display');
  svg.setAttribute('role', 'img');
  svg.setAttribute('aria-label', 'Electrical drawing');
  canvas.id = 'sheet-editor-panel';
  canvas.setAttribute('role', 'tabpanel');
  canvas.append(svg);
  const empty = element(
    'div',
    'canvas-empty',
    'No drawing sheets. Use Sheets and paper to review a new sheet and attach an existing drawing view. Electrical objects remain available in the explorer.',
  );
  canvas.append(empty);
  const reportPane = element('section', 'report-pane');
  reportPane.hidden = true;
  const reportHeader = element('div', 'pane-header');
  const reportTitle = element('strong', '', 'Connection table');
  reportHeader.append(reportTitle);
  const close = closeButton();
  close.addEventListener('click', () => {
    reportPane.hidden = true;
  });
  const exportCsv = element('button', 'plain', 'Export wire list CSV');
  exportCsv.dataset.action = 'reports.wires.export';
  exportCsv.addEventListener('click', () => action('reports.wires.export'));
  reportHeader.append(exportCsv, close);
  const reportBody = element('div', 'report-body');
  reportPane.append(reportHeader, reportBody);
  const placement = element('div', 'placement-pane');
  center.append(placement, canvas, reportPane);
  const inspectorCount = element('span', 'pane-tag', 'NO SELECTION');
  const inspector = element('div', 'inspector editor-inspector');
  const status = element('footer', 'statusbar');
  const statusText = element('span', 'status-message', 'Connecting to the document engine…');
  statusText.setAttribute('role', 'status');
  const selectionStatus = element('span', 'status-cell selection-status', 'No selection');
  selectionStatus.setAttribute('aria-label', 'Editor selection');
  const zoom = element('span', 'status-cell', '100%');
  zoom.setAttribute('aria-label', 'Editor zoom');
  const units = element('span', 'status-cell', 'mm');
  const connection = element('span', 'status-cell', 'Rust engine');
  const grid = new GridControl(action);
  const undoSheetDeletion = element('button', 'plain', 'Undo sheet deletion');
  undoSheetDeletion.hidden = true;
  undoSheetDeletion.dataset.action = 'document.undo';
  undoSheetDeletion.onclick = () => action('document.undo', capture());
  status.append(
    undoSheetDeletion,
    statusText,
    selectionStatus,
    zoom,
    units,
    connection,
    grid.button,
  );
  const surfaces = new EditorSurfaces(workspace, panes, tabs, selectionStatus, zoom);
  surfaces.register('sheet', {
    grid: sheetGridContext,
    label: 'Drawing sheet editor',
    explorer: {
      title: 'Project',
      label: 'Project explorer',
      body: navigation,
      header: explorerModes,
    },
    center,
    inspector: {
      title: 'Properties',
      label: 'Properties',
      body: inspector,
      header: inspectorCount,
    },
  });
  surfaces.activate('sheet');
  const palette = element('dialog', 'palette');
  const search = element('input', 'palette-search');
  search.placeholder = 'Search commands…';
  search.setAttribute('aria-label', 'Search commands');
  const results = element('div', 'palette-results');
  palette.append(search, results);
  app.append(menu, ribbon, workspace, status, palette);
  panes.refresh();
  return {
    app,
    workspace,
    surfaces,
    panes,
    ribbon,
    title,
    tree,
    explorerModes,
    editorTabs,
    canvas,
    placement,
    svg,
    empty,
    inspector,
    inspectorCount,
    grid,
    statusText,
    undoSheetDeletion,
    selectionStatus,
    zoom,
    connection,
    palette,
    search,
    results,
    reportPane,
    reportTitle,
    reportBody,
  };
}
export type Shell = ReturnType<typeof createShell>;
