/** Sheet inspector composition and review lifetime, outside the workspace root. */
import { keyOf } from '../bridge/types';
import type { Context, PropertyRow, Reply, Snapshot, Target } from '../bridge/types';
import type { SheetProperties } from '../editors/sheet/sheet-properties';
import { menuEntry } from './menu-entry';
export class SheetInspection {
  constructor(
    private properties: SheetProperties,
    private owner: {
      context: () => Context;
      snapshot: () => Snapshot | null;
      targets: () => Target[];
      blocked: () => boolean;
      run: (operation: () => Promise<void>) => Promise<void>;
      apply: (r: Reply) => Promise<void>;
      changed: () => void;
      focus: () => void;
      action: (id: string, context: Context) => void;
    },
  ) {}
  render(rows: PropertyRow[]) {
    const targets = this.owner.targets();
    const picture =
      targets.length === 1 && targets[0].kind === 'picture'
        ? this.owner
            .snapshot()
            ?.scene.find((r) => r.target.kind === 'picture' && r.target.id === targets[0].id)
        : undefined;
    const inspected = structuredClone(this.owner.context());
    if (
      this.properties.render(
        JSON.stringify([inspected.revision.epoch, inspected.sheet, inspected.selection]),
        picture ? rows.filter((r) => r.key !== 'drawing_position') : rows,
        targets.length,
        inspected,
        picture,
      ) === false
    )
      return;
    if (targets.length === 1 && targets[0].kind === 'subsystem') {
      const body = this.properties.objectActions();
      if (!body) return;
      for (const [label, id] of [
        ['Make local', 'project.subsystems.make_local'],
        ['Forget ancestry', 'project.subsystems.forget_ancestry'],
      ]) {
        const button = menuEntry(label, id);
        button.disabled = true;
        button.addEventListener('click', () => {
          if (!button.disabled) this.owner.action(id, inspected);
        });
        body.append(button);
      }
      this.owner.changed();
    }
  }
  bindCanvas(
    canvas: HTMLElement,
    pending: () => boolean,
    choose: (target: Target | null, additive: boolean, pendingClick: boolean) => unknown,
  ) {
    // Completing a field may select a destination, but must not start a drag as well.
    canvas.addEventListener(
      'pointerdown',
      (event) => {
        if (!pending() || ![0, 2].includes(event.button)) return;
        const key = (event.target as Element).closest<HTMLElement>('[data-object]')?.dataset.object;
        const target =
          this.owner.snapshot()?.objects.find((row) => keyOf(row.target) === key)?.target ?? null;
        event.preventDefault();
        event.stopImmediatePropagation();
        void choose(target, event.shiftKey, true);
      },
      true,
    );
  }
}
