/** Captured source-to-drawing choices. Navigation waits for the shared queue to release. */
import {
  keyOf,
  type Context,
  type DrawingLocations,
  type Reply,
  type Target,
} from '../bridge/types';
import { send, inputId } from '../bridge/transport';
import { element } from '../shared/controls/ui';
import type { Shell } from './shell';
type Navigation = NonNullable<Reply['object_navigation']>;
type Pending = { kind: 'navigate'; row: Navigation } | { kind: 'choose'; row: DrawingLocations };
/** Selection/focus changes never replace a captured physical source. */
export function navigationStamp(context: Context): string {
  return JSON.stringify([context.revision, context.view, context.sheet ?? null, context.selection]);
}
export class ObjectNavigation {
  private dialog = element('dialog', 'project-menu drawing-locations');
  private pending: Pending | null = null;
  private captured: DrawingLocations | null = null;
  private invoked = false;
  get active() {
    return this.dialog.open;
  }
  constructor(
    private owner: {
      shell: Shell;
      context: () => Context;
      busy: () => boolean;
      blocked: () => boolean;
      run: (operation: () => Promise<void>) => Promise<void>;
      apply: (reply: Reply) => Promise<void>;
      reveal: (row: Navigation) => Promise<void>;
      preview: (target: Target | null) => void;
      changed: () => void;
      status: (message: string, error?: boolean) => void;
    },
  ) {
    this.dialog.setAttribute('aria-label', 'Choose drawing location');
    this.dialog.dataset.focus = 'workspace';
    this.dialog.addEventListener('click', (event) => {
      if (event.target === this.dialog) this.dialog.close();
    });
    this.dialog.addEventListener('close', () => {
      if (this.dialog.open) return;
      const source = this.captured;
      this.captured = null;
      owner.preview(null);
      if (!this.invoked) {
        const row =
          source?.context.focus === 'tree'
            ? [...owner.shell.tree.querySelectorAll<HTMLElement>('button[data-object]')].find(
                (node) => node.dataset.object === keyOf(source.context.selection[0]),
              )
            : null;
        (row ?? owner.shell.canvas).focus({ preventScroll: true });
      }
      owner.changed();
    });
    this.dialog.addEventListener('keydown', (event) => {
      if (event.isComposing || (event.repeat && ['Enter', ' '].includes(event.key))) {
        event.preventDefault();
        return;
      }
      if (
        event.altKey ||
        event.ctrlKey ||
        event.metaKey ||
        event.shiftKey ||
        !['ArrowUp', 'ArrowDown', 'Home', 'End'].includes(event.key)
      )
        return;
      const rows = [...this.dialog.querySelectorAll<HTMLButtonElement>('button[data-destination]')];
      if (!rows.length) return;
      event.preventDefault();
      event.stopPropagation();
      const at = rows.indexOf(document.activeElement as HTMLButtonElement);
      rows[
        event.key === 'Home'
          ? 0
          : event.key === 'End'
            ? rows.length - 1
            : (at + (event.key === 'ArrowDown' ? 1 : -1) + rows.length) % rows.length
      ]?.focus();
    });
    window.addEventListener('blur', () => {
      if (this.active) this.dialog.close();
    });
    owner.shell.app.append(this.dialog);
  }
  receive(row: Navigation) {
    this.pending = { kind: 'navigate', row: structuredClone(row) };
    if (!this.owner.busy()) void this.flush();
  }
  locations(row: DrawingLocations) {
    this.pending = { kind: 'choose', row: structuredClone(row) };
    if (!this.owner.busy()) void this.flush();
  }
  async flush() {
    if (this.owner.busy()) return;
    const pending = this.pending;
    this.pending = null;
    if (!pending) return;
    if (pending.kind === 'navigate') {
      if (!this.owner.blocked()) await this.owner.reveal(pending.row);
    } else this.open(pending.row);
  }
  sync() {
    if (
      this.active &&
      this.captured &&
      navigationStamp(this.captured.context) !== navigationStamp(this.owner.context())
    ) {
      this.dialog.close();
      this.owner.status('The source or document changed. Choose Locate on drawing again.', true);
    }
  }
  private open(row: DrawingLocations) {
    if (
      this.owner.blocked() ||
      row.context.selection.length !== 1 ||
      !row.candidates.length ||
      navigationStamp(row.context) !== navigationStamp(this.owner.context())
    ) {
      this.owner.status('The source or document changed. Choose Locate on drawing again.', true);
      return;
    }
    this.captured = row;
    this.invoked = false;
    const heading = element('strong', 'command-menu-heading', `Locate · ${row.label}`);
    heading.title = `${row.label}\n${keyOf(row.context.selection[0])}`;
    this.dialog.replaceChildren(heading);
    row.candidates.forEach((destination, index) => {
      const button = element('button', 'drawing-location-row');
      button.type = 'button';
      button.dataset.destination = `${destination.sheet}/${keyOf(destination.target)}`;
      const sheet = `${destination.sheet_number} · ${destination.sheet_title}`;
      const detail = `${destination.view_name} · ${destination.target.kind}`;
      button.append(
        element('span', '', sheet),
        element('small', '', `${destination.label} · ${detail}`),
      );
      button.title = `${sheet}\n${detail}\n${destination.target.kind} · ${destination.target.id}\nSheet ${destination.sheet} · View ${destination.view}`;
      button.setAttribute(
        'aria-label',
        `${sheet}, ${destination.label}, ${detail}, ${index + 1} of ${row.candidates.length}, ID ${destination.target.id}, sheet ID ${destination.sheet}`,
      );
      const preview = () =>
        this.owner.preview(
          destination.view === this.owner.context().view ? destination.target : null,
        );
      button.addEventListener('focus', preview);
      button.addEventListener('pointerenter', preview);
      button.addEventListener('click', () => {
        if (navigationStamp(row.context) !== navigationStamp(this.owner.context())) {
          this.sync();
          return;
        }
        this.invoked = true;
        this.dialog.close();
        if (this.owner.blocked()) return;
        void this.owner.run(async () => {
          await this.owner.apply(
            await send({
              type: 'locate_representation',
              context: row.context,
              target: destination.target,
              sheet: destination.sheet,
              input: inputId(),
            }),
          );
        });
      });
      this.dialog.append(button);
    });
    const cancel = element('button', '', 'Cancel');
    cancel.type = 'button';
    cancel.addEventListener('focus', () => this.owner.preview(null));
    cancel.addEventListener('click', () => this.dialog.close());
    this.dialog.append(cancel);
    this.dialog.showModal();
    this.owner.changed();
    this.dialog.querySelector<HTMLButtonElement>('button')?.focus();
  }
}
