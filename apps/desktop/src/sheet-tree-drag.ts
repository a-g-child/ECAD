/** Explorer ordering gestures retain the original project revision and document membership. */
import type { Context, Snapshot } from './bridge/types';
const sheetType = 'application/x-ecad-project-sheet';
export class SheetTreeDrag {
  private snapshot: Snapshot | null = null;
  private drag: {
    id: string;
    document: string;
    order: string[];
    offset: number;
    context: Context;
  } | null = null;
  constructor(
    private tree: HTMLElement,
    private owner: {
      enabled: () => boolean;
      context: () => Context;
      move: (id: string, index: number, context: Context) => Promise<void>;
    },
  ) {
    tree.addEventListener('dragstart', (event) => {
      const row = this.row(event);
      const document = this.snapshot?.drawing_documents.find(
        (d) => d.id === row?.dataset.sheetDocument,
      );
      if (
        !row ||
        row.disabled ||
        !document ||
        !event.dataTransfer ||
        !this.enabled() ||
        document.sheets.length < 2
      ) {
        event.preventDefault();
        return;
      }
      this.clear();
      this.drag = {
        id: row.dataset.sheet!,
        document: document.id,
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
      this.mark(target.row, target.after);
    });
    tree.addEventListener('dragleave', (event) => {
      if (!tree.contains(event.relatedTarget as Node | null)) this.mark(null);
    });
    tree.addEventListener('drop', (event) => {
      const target = this.target(event),
        drag = this.drag;
      if (target && drag && event.dataTransfer?.getData(sheetType) === drag.id) {
        event.preventDefault();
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
    const row = this.row(event);
    if (
      !this.drag ||
      !this.enabled() ||
      !row ||
      row.disabled ||
      row.dataset.sheetDocument !== this.drag.document ||
      !this.drag.order.includes(row.dataset.sheet!) ||
      !event.dataTransfer?.types.includes(sheetType)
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
