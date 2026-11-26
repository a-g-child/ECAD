/** Remembered pane visibility is shared by real editors, never document history. */
import { element, icon } from '../shared/controls/ui';
import { LayoutPreferences, type PaneVisibility } from './layout-preferences';
import { paneSeparator } from './pane-separator';
import type { Pane } from './layout-preferences';
export class WorkspacePanes {
  private preferences: LayoutPreferences;
  private get collapsed() {
    return this.preferences.collapsed;
  }
  private controls: {
    kind: Pane;
    pane: HTMLElement;
    button: HTMLButtonElement;
    rail: HTMLButtonElement;
    separator: HTMLElement;
  }[] = [];
  constructor(
    private workspace: HTMLElement,
    private action: (id: string) => void,
    private displayRibbon: (collapsed: boolean) => void,
  ) {
    this.preferences = new LayoutPreferences(() => this.refresh());
  }
  get preferenceValue() {
    return this.preferences.value;
  }
  get preferenceIssue() {
    return this.preferences.issue;
  }
  previewPreference(value: PaneVisibility) {
    this.preferences.preview(value);
    this.refresh();
  }
  cancelPreference() {
    this.preferences.cancel();
    this.refresh();
  }
  applyPreference(value: PaneVisibility, replaceRetained: boolean) {
    this.preferences.save(value, replaceRetained);
    this.refresh();
  }
  attach(kind: Pane, pane: HTMLElement, header: HTMLElement) {
    const button = element('button', 'pane-toggle');
    const rail = element('button', 'pane-rail', kind === 'explorer' ? 'Explorer' : 'Properties');
    const id = `workspace-pane-${kind}-${this.controls.length}`;
    pane.id = id;
    for (const control of [button, rail]) {
      control.type = 'button';
      control.dataset.action = `workspace.panes.${kind}`;
      control.setAttribute('aria-controls', id);
      control.addEventListener('click', () => this.action(control.dataset.action!));
    }
    header.append(button);
    const separator = paneSeparator(
      kind,
      pane,
      (width) => {
        this.preferences.save({ ...this.collapsed, [`${kind}Width`]: width });
        this.refresh();
      },
      (width) => this.showWidth(kind, width),
    );
    pane.append(rail, separator);
    this.controls.push({ kind, pane, button, rail, separator });
    this.refresh();
  }
  toggle(kind: Pane) {
    this.preferences.save({ ...this.collapsed, [kind]: !this.collapsed[kind] });
    this.refresh();
    // Dispatch temporarily disables buttons; restore focus after the host unlocks them.
    requestAnimationFrame(() => {
      const entry = this.controls.find(
        (c) =>
          c.kind === kind &&
          c.pane.getClientRects().length &&
          getComputedStyle(c.pane).visibility !== 'hidden',
      );
      if (entry) (this.collapsed[kind] ? entry.rail : entry.button).focus({ preventScroll: true });
    });
  }
  toggleRibbon() {
    this.preferences.save({ ...this.collapsed, ribbon: !this.collapsed.ribbon });
    this.refresh();
  }
  show(kind: Pane) {
    if (this.collapsed[kind]) this.preferences.save({ ...this.collapsed, [kind]: false });
    this.refresh();
  }
  layout(kind: 'drafting' | 'inspecting' | 'reset') {
    if (kind === 'reset') this.preferences.reset();
    else
      this.preferences.save({
        ...this.collapsed,
        explorer: false,
        properties: kind === 'drafting',
      });
    this.refresh();
    requestAnimationFrame(() => {
      for (const canvas of this.workspace.querySelectorAll<HTMLElement>('[data-focus="canvas"]'))
        if (canvas.getClientRects().length) {
          canvas.focus({ preventScroll: true });
          break;
        }
    });
  }
  private showWidth(kind: Pane, width: number) {
    this.workspace.style.setProperty(`--${kind}-open-width`, `${width}px`);
  }
  /** Refresh mounted pane controls and preference feedback. */
  refresh() {
    const note = document.querySelector<HTMLElement>('[data-layout-note]');
    if (note) {
      note.textContent = this.preferences.issue;
      note.hidden = !this.preferences.issue;
    }
    for (const kind of ['drafting', 'inspecting'] as const)
      document
        .querySelector(`[data-action="workspace.layout.${kind}"]`)
        ?.setAttribute(
          'aria-pressed',
          String(!this.collapsed.explorer && this.collapsed.properties === (kind === 'drafting')),
        );
    this.displayRibbon(this.collapsed.ribbon);
    this.workspace.dataset.explorerCollapsed = String(this.collapsed.explorer);
    this.workspace.dataset.propertiesCollapsed = String(this.collapsed.properties);
    for (const { kind, pane, button, rail, separator } of this.controls) {
      const collapsed = this.collapsed[kind];
      const width = this.collapsed[`${kind}Width`];
      this.showWidth(kind, width);
      separator.setAttribute('aria-valuenow', String(width));
      pane.classList.toggle('pane-collapsed', collapsed);
      button.replaceChildren(icon(kind === 'explorer' ? 'chevronLeft' : 'chevronRight'));
      button.title = `Collapse ${kind} pane`;
      rail.title = `Expand ${kind} pane`;
      button.setAttribute('aria-label', button.title);
      rail.setAttribute('aria-label', rail.title);
      for (const control of [button, rail])
        control.setAttribute('aria-expanded', String(!collapsed));
    }
  }
}
