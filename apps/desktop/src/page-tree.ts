/** Project/document/sheet navigation uses stable identities and never electrical object selection. */
import type { Snapshot } from './bridge/types';
import { element } from './shared/controls/ui';
import { treeIcon } from './shared/controls/tree-icon';
export function renderPageTree(
  container: HTMLElement,
  snapshot: Snapshot,
  active: string,
  opened: Map<string, boolean>,
  locked: boolean,
  show: (id: string) => void,
  settings: (id: string) => void,
  projectMenu: (event: MouseEvent) => void,
) {
  container.replaceChildren();
  const branch = (key: string, label: string, depth: number) => {
    const details = element('details', 'tree-branch page-branch');
    details.dataset.node = key;
    details.open = opened.get(key) ?? true;
    const summary = element('summary');
    summary.style.paddingInlineStart = `calc(4px + ${depth} * var(--tree-indent))`;
    summary.append(
      treeIcon(depth === 0 ? 'project' : 'document'),
      element('span', 'tree-label', label),
    );
    summary.title = label;
    details.append(summary);
    return details;
  };
  const root = branch(`project:${snapshot.revision.epoch}`, snapshot.name, 0);
  root.classList.add('project-root');
  root.querySelector('summary')!.title = snapshot.path ?? snapshot.name;
  root.querySelector('summary')!.addEventListener('contextmenu', (event) => {
    event.preventDefault();
    event.stopPropagation();
    projectMenu(event);
  });
  container.append(root);
  const sheets = new Map(snapshot.sheets.map((s) => [s.id, s]));
  for (const document of snapshot.drawing_documents) {
    const elide = snapshot.drawing_documents.length === 1 && document.is_default;
    const parent = elide
      ? root
      : branch(`document:${document.id}`, `${document.number} · ${document.title}`, 1);
    if (!elide) {
      parent.dataset.document = document.id;
      root.append(parent);
    }
    for (const id of document.sheets) {
      const sheet = sheets.get(id);
      if (!sheet) throw new Error('The page explorer references an unavailable sheet');
      const button = element('button', 'tree-item page-item');
      button.type = 'button';
      button.dataset.sheet = id;
      button.dataset.sheetDocument = document.id;
      button.style.paddingInlineStart = `calc(22px + ${elide ? 1 : 2} * var(--tree-indent))`;
      button.title = `${sheet.number}\n${sheet.title}${sheet.kind === 'cover' ? '\nCover sheet' : sheet.kind === 'drawing-list' ? '\nDrawing list' : sheet.view ? '' : '\nBlank sheet'}`;
      button.classList.toggle('selected', id === active);
      if (id === active) button.setAttribute('aria-current', 'page');
      button.disabled = locked;
      button.append(
        treeIcon('sheet'),
        element('span', 'tree-label', `${sheet.number} · ${sheet.title}`),
      );
      button.addEventListener('click', () => {
        if (!button.disabled) show(id);
      });
      button.addEventListener('contextmenu', (event) => {
        event.preventDefault();
        event.stopPropagation();
        if (!button.disabled) settings(id);
      });
      parent.append(button);
    }
    if (!document.sheets.length) {
      const note = element(
        'p',
        'tree-empty',
        elide
          ? 'No sheets. Use Sheets and paper to create or attach one.'
          : 'No sheets in this document.',
      );
      parent.append(note);
    }
  }
}
