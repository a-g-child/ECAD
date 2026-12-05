/** Captured project context menu. Entries dispatch registered actions after closing the popup. */
import type { Context } from './bridge/types';
import type { Shell } from './workspace/shell';
import { element } from './shared/controls/ui';
import { menuEntry } from './workspace/menu-entry';
export class ProjectMenu {
  private dialog = element('dialog', 'project-menu');
  private newFolder: HTMLButtonElement;
  private removeFolder: HTMLButtonElement;
  private paste: HTMLButtonElement;
  private projectItems: HTMLElement[];
  private sheetItems: HTMLElement[];
  private sheetId: string | null = null;
  private captured: Context | null = null;
  get targetSheet() {
    return this.active ? this.sheetId : null;
  }
  get active() {
    return this.dialog.open;
  }
  constructor(
    shell: Shell,
    private canPaste: () => boolean,
    private refreshControls: () => void,
    dispatch: (id: string, context: Context, sheet: string | null) => void,
  ) {
    this.dialog.setAttribute('aria-label', 'Project menu');
    const entry = (label: string, id: string) => {
      const button = menuEntry(label, id);
      button.type = 'button';
      button.dataset.action = id;
      button.addEventListener('click', () => {
        const context = this.captured;
        this.dialog.close();
        if (context) dispatch(id, context, this.sheetId);
      });
      return button;
    };
    const add = element('details', 'project-add');
    add.open = true;
    add.append(
      element('summary', '', 'Add new…'),
      entry('Schematic sheet…', 'drawing.sheet.new_schematic'),
      entry('Cover sheet…', 'drawing.sheet.new_cover'),
      entry('Drawing list sheet…', 'drawing.sheet.new_list'),
    );
    this.newFolder = entry('New folder…', 'drawing.folder.new');
    this.removeFolder = entry('Remove empty folder', 'drawing.folder.remove');
    this.paste = entry('Paste sheet', 'drawing.sheet.paste');
    this.projectItems = [
      entry('Properties…', 'document.metadata.edit'),
      this.paste,
      this.newFolder,
      add,
    ];
    this.sheetItems = [
      entry('Sheet properties…', 'drawing.sheets.edit'),
      entry('Rename sheet…', 'drawing.sheet.rename'),
      entry('Move to folder…', 'drawing.sheet.folder'),
      entry('Copy sheet', 'drawing.sheet.copy'),
      this.paste,
      entry('Duplicate sheet', 'drawing.sheet.duplicate'),
      entry('Delete sheet', 'drawing.sheet.delete'),
    ];
    this.dialog.addEventListener('keydown', (event) => {
      const buttons = [...this.dialog.querySelectorAll('button')].filter(
        (b) => b.getClientRects().length && !b.disabled,
      );
      const index = buttons.indexOf(document.activeElement as HTMLButtonElement);
      const next = { ArrowDown: index + 1, ArrowUp: index - 1, Home: 0, End: buttons.length - 1 }[
        event.key
      ];
      if (buttons.length && next !== undefined) {
        event.preventDefault();
        buttons[(next + buttons.length) % buttons.length].focus();
      }
    });
    this.dialog.addEventListener('click', (event) => {
      if (event.target === this.dialog) this.dialog.close();
    });
    shell.app.append(this.dialog);
  }
  open(event: MouseEvent, context: Context, document?: string, folder?: string) {
    this.captured = {
      ...context,
      selection: [],
      sheet: null,
      view: null,
      sheet_document: document,
      sheet_folder: folder,
      route_segment: null,
      route_segments: {},
      cable_segments: {},
      focus: 'tree',
    };
    this.sheetId = null;
    const items = document ? [this.newFolder, this.paste] : this.projectItems;
    const summary = event.currentTarget as HTMLElement;
    if (folder && !summary.parentElement?.querySelector('button[data-sheet], details'))
      items.push(this.removeFolder);
    this.show(event, folder ? 'Folder menu' : document ? 'Document menu' : 'Project menu', items);
  }
  openSheet(event: MouseEvent, context: Context, id: string) {
    this.sheetId = id;
    this.captured = context;
    this.show(event, 'Sheet menu', this.sheetItems);
  }
  private show(event: MouseEvent, label: string, items: HTMLElement[]) {
    this.dialog.classList.toggle('sheet-context-menu', items === this.sheetItems);
    this.dialog.setAttribute('aria-label', label);
    this.paste.disabled = !this.canPaste();
    this.dialog.replaceChildren(...items);
    this.dialog.showModal();
    if (items === this.sheetItems) this.refreshControls();
    const b = this.dialog.getBoundingClientRect();
    this.dialog.style.left = `${Math.max(8, Math.min(event.clientX, window.innerWidth - b.width - 8))}px`;
    this.dialog.style.top = `${Math.max(8, Math.min(event.clientY, window.innerHeight - b.height - 8))}px`;
    this.dialog.querySelector<HTMLButtonElement>('button:enabled')?.focus();
  }
}
