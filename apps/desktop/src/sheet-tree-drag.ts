/** Explorer ordering gestures retain the original project revision and document membership. */
import type { Context, Snapshot } from './bridge/types';
const sheetType = 'application/x-ecad-project-sheet';
export class SheetTreeDrag {
  private snapshot: Snapshot | null = null;
  private drag: {
    id: string;
    document: string;
    folder: string;
    order: string[];
    offset: number;
    context: Context;
  } | null = null;
  constructor(
    private tree: HTMLElement,
    private owner: {
      enabled: () => boolean;
      context: () => Context;
      file: (id: string, folder: string, context: Context) => Promise<void>;
      move: (id: string, index: number, context: Context) => Promise<void>;
    },
  ) {
    tree.addEventListener('dragstart', (event) => {
      const row = this.row(event);
      const document = this.snapshot?.drawing_documents.find(
        (d) => d.id === row?.dataset.sheetDocument,
      );
      if (!row || row.disabled || !document || !event.dataTransfer || !this.enabled()) {
        event.preventDefault();
        return;
      }
      this.clear();
      this.drag = {
        id: row.dataset.sheet!,
        document: document.id,
        folder: row.closest<HTMLElement>('details[data-folder]')?.dataset.folder ?? '',
        order: [...document.sheets],
        offset: this.snapshot!.sheets.findIndex((s) => s.id === document.sheets[0]),
        context: structuredClone(this.owner.context()),
      };
      event.dataTransfer.setData(sheetType, this.drag.id);
      event.dataTransfer.effectAllowed = 'move';
      row.classList.add('sheet-dragging');
      row.focus({ preventScroll: true });
    });
    tree.addEventListener('dragover', (event) => {
      this.mark(null);
      const target = this.target(event);
      if (!target) return;
      event.preventDefault();
      event.dataTransfer!.dropEffect = 'move';
      if ('folder' in target) target.row.dataset.sheetDrop = 'folder';
      else this.mark(target.row, target.after);
    });
    tree.addEventListener('dragleave', (event) => {
      if (!tree.contains(event.relatedTarget as Node | null)) this.mark(null);
    });
    tree.addEventListener('drop', (event) => {
      const target = this.target(event),
        drag = this.drag;
      if (target && drag && event.dataTransfer?.getData(sheetType) === drag.id) {
        event.preventDefault();
        if (target.folder !== undefined) {
          this.clear();
          void owner.file(drag.id, target.folder, {
            ...drag.context,
            sheet: drag.id,
            view: this.snapshot!.sheets.find((s) => s.id === drag.id)!.view,
            selection: [],
            route_segment: null,
            route_segments: {},
            cable_segments: {},
            focus: 'tree',
          });
          return;
        }
        const slot = drag.order.indexOf(target.row.dataset.sheet!) + Number(target.after);
        const from = drag.order.indexOf(drag.id);
        const index = slot - Number(from < slot);
        this.clear();
        if (index !== from) void owner.move(drag.id, drag.offset + index, drag.context);
      } else this.clear();
    });
    tree.addEventListener('dragend', () => this.clear());
    tree.addEventListener('keydown', (event) => {
      if (event.key === 'Escape') this.clear();
    });
  }
  update(snapshot: Snapshot) {
    this.clear();
    this.snapshot = snapshot;
  }
  enabled() {
    return this.tree.dataset.mode === 'pages' && this.owner.enabled();
  }
  clear() {
    this.drag = null;
    this.mark(null);
    this.tree.querySelector('.sheet-dragging')?.classList.remove('sheet-dragging');
  }
  private row(event: Event) {
    return (event.target as Element).closest<HTMLButtonElement>('button[data-sheet]');
  }
  private target(event: DragEvent) {
    if (!this.drag || !this.enabled() || !event.dataTransfer?.types.includes(sheetType))
      return null;
    const hit = event.target as Element;
    if (
      hit === this.tree ||
      hit.matches('.project-root, .project-root > summary, .project-root > summary *')
    ) {
      // The background and project heading unfile within the sheet's own document.
      const heading = this.tree.querySelector<HTMLElement>(
        `summary[data-folder-document="${this.drag.document}"]`,
      );
      return heading && this.drag.folder ? { row: heading, folder: '' } : null;
    }
    const summary = hit.closest<HTMLElement>('summary[data-folder-document]');
    if (summary?.dataset.folderDocument === this.drag.document) {
      const folder = summary.parentElement?.dataset.folder ?? '';
      return folder === this.drag.folder ? null : { row: summary, folder };
    }
    const row = this.row(event);
    if (
      !row ||
      row.disabled ||
      row.dataset.sheetDocument !== this.drag.document ||
      !this.drag.order.includes(row.dataset.sheet!) ||
      (row.closest<HTMLElement>('details[data-folder]')?.dataset.folder ?? '') !== this.drag.folder
    )
      return null;
    const bounds = row.getBoundingClientRect();
    return { row, after: event.clientY >= bounds.y + bounds.height / 2 };
  }
  private mark(row: HTMLElement | null, after = false) {
    for (const marked of this.tree.querySelectorAll<HTMLElement>('[data-sheet-drop]'))
      delete marked.dataset.sheetDrop;
    if (row) row.dataset.sheetDrop = after ? 'after' : 'before';
  }
}
