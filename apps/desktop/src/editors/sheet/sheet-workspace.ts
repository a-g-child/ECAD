/** Active sheet and per-sheet cameras are workspace state, never document commands. */
import type { SheetRow, Snapshot, Target } from '../../bridge/types';
import type { Shell } from '../../workspace/shell';
import type { DrawingCanvas } from '../../canvas';
import { element } from '../../shared/controls/ui';
export class SheetWorkspace {
  private snapshot: Snapshot | null = null;
  private current = '';
  private layout = '';
  private deliberatelyEmpty = false;
  private selections = new Map<string, Target[]>();
  private cameras = new Map<string, { layout: string; box: number[] }>();
  private badge = element('div', 'paper-badge');
  get id() {
    return this.current;
  }
  get sheet() {
    return this.snapshot?.sheets.find((s) => s.id === this.current) ?? null;
  }
  get view() {
    return this.sheet?.view ?? null;
  }
  constructor(
    private shell: Shell,
    private drawing: DrawingCanvas,
    private changed: (selection: Target[]) => void,
    private selected: () => Target[],
    editSheets: () => void,
  ) {
    shell.canvas.append(this.badge);
    const create = element('button', 'plain', 'Sheets and paper');
    create.dataset.action = 'drawing.sheets.edit';
    create.addEventListener('click', editSheets);
    // The empty-state action is dispatched by the same action surface as the ribbon.
    shell.empty.append(document.createElement('br'), create);
  }
  update(snapshot: Snapshot, replaced: boolean) {
    const previous = this.current;
    if (replaced) {
      this.cameras.clear();
      this.selections.clear();
      this.deliberatelyEmpty = false;
      this.current = '';
      this.layout = '';
    }
    this.snapshot = snapshot;
    for (const id of this.cameras.keys())
      if (!snapshot.sheets.some((s) => s.id === id)) this.cameras.delete(id);
    if (!snapshot.sheets.some((s) => s.id === this.current))
      this.current = this.deliberatelyEmpty ? '' : (snapshot.sheets[0]?.id ?? '');
    for (const id of this.selections.keys())
      if (!snapshot.sheets.some((s) => s.id === id)) this.selections.delete(id);
    this.render(replaced || previous !== this.current);
    return previous !== this.current || replaced;
  }
  show(id: string) {
    if (id && !this.snapshot?.sheets.some((s) => s.id === id)) {
      return false;
    }
    if (id === this.current) return true;
    if (this.current) {
      this.cameras.set(this.current, { layout: this.layout, box: this.drawing.camera() });
      this.selections.set(this.current, structuredClone(this.selected()));
    }
    this.deliberatelyEmpty = !id;
    this.current = id;
    this.render(true);
    const camera = this.cameras.get(id);
    if (camera?.layout === this.layout) this.drawing.restoreCamera(camera.box);
    this.changed(structuredClone(this.selections.get(id) ?? []));
    return true;
  }
  private render(fit: boolean) {
    const sheet = this.sheet;
    const frame = this.snapshot?.sheet_frames.find((f) => f.sheet === this.current) ?? null;
    const layout = sheet ? layoutKey(sheet) : '';
    const layoutChanged = layout !== this.layout;
    if (layoutChanged || fit) this.drawing.cancelGesture();
    this.layout = layout;
    this.shell.empty.hidden = !!sheet;
    this.badge.hidden = !sheet;
    const list = this.snapshot?.drawing_lists.find((l) => l.sheet === this.current) ?? null;
    this.drawing.setSheet(
      sheet,
      frame,
      list,
      this.snapshot?.hierarchy.find((h) => h.sheet === this.current) ?? null,
      this.snapshot?.connection_labels?.filter((l) => l.sheet === this.current) ?? [],
      this.snapshot?.global_labels.filter((l) => l.view === sheet?.view) ?? [],
      this.snapshot?.named_nets ?? [],
    );
    this.drawing.render(
      this.snapshot?.scene.filter((r) => r.view === sheet?.view) ?? [],
      fit || layoutChanged,
    );
    if (!sheet) {
      this.shell.empty.firstChild!.textContent = this.deliberatelyEmpty
        ? 'No open drawing sheets. Open a sheet from the Project explorer.'
        : 'No drawing sheets. Use Sheets and paper to create or attach one.';
      return;
    }
    const uses = this.snapshot!.sheets.filter((s) => s.view && s.view === sheet.view).length;
    const messages = [`${sheet.number} · ${sheet.title}`];
    if (uses > 1) messages.push(`Shared drawing on ${uses} sheets · edits appear on all`);
    if (!sheet.view && sheet.kind === 'schematic')
      messages.push('Blank sheet · attach a drawing view in Sheets and paper');
    if (sheet.kind === 'cover') messages.push('Cover sheet');
    if (list)
      messages.push(
        `Drawing list · ${list.ordinal}/${list.page_count}${list.remaining !== '0' ? ` · ${list.remaining} drawings need more list pages` : ''}`,
      );
    if (frame?.title_block_too_small) messages.push('Title block cannot fit');
    const unplaced = this.snapshot!.views.filter(
      (v) => !this.snapshot!.sheets.some((s) => s.view === v.id),
    ).length;
    if (unplaced)
      messages.push(`${unplaced} unplaced drawing view(s) · attach using Sheets and paper`);
    this.badge.textContent = messages.join(' · ');
    this.badge.title = this.badge.textContent;
  }
}
function layoutKey(s: SheetRow) {
  return JSON.stringify([
    s.width,
    s.height,
    s.view,
    s.paper_x,
    s.paper_y,
    s.source_x,
    s.source_y,
    s.numerator,
    s.denominator,
  ]);
}
