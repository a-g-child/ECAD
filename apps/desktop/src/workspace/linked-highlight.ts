/** Transient identity links. No selection, navigation or document commands are issued here. */
import { keyOf, type ObjectLink, type Target } from '../bridge/types';
import type { Shell } from './shell';
/** Expand one direction only: related sources must not pull in sibling representations. */
export function linkedKeys(key: string, view: string | null, links: ObjectLink[]): Set<string> {
  const keys = new Set([key]);
  for (const link of links) {
    if (link.view !== view) continue;
    if (keyOf(link.drawing) === key) link.sources.forEach((source) => keys.add(keyOf(source)));
    else if (link.sources.some((source) => keyOf(source) === key)) keys.add(keyOf(link.drawing));
  }
  return keys;
}
export class LinkedHighlight {
  private key = '';
  private previewKey = '';
  private stamp = '';
  constructor(
    private owner: {
      shell: Shell;
      state: () => {
        revision: unknown;
        view: string | null;
        sheet?: string | null;
        object_links?: ObjectLink[];
      } | null;
      blocked: () => boolean;
    },
  ) {
    for (const root of [owner.shell.tree, owner.shell.svg]) {
      root.addEventListener('pointerover', (event) => {
        if (this.owner.blocked()) return this.clear();
        this.key =
          (event.target as Element).closest<HTMLElement>('[data-object]')?.dataset.object ?? '';
        this.refresh();
      });
      root.addEventListener('pointerleave', () => this.clear());
      root.addEventListener('pointerout', (event) => {
        const next = (event as PointerEvent).relatedTarget;
        if (!(next instanceof Element) || !root.contains(next)) return this.clear();
        this.key = next.closest<HTMLElement>('[data-object]')?.dataset.object ?? '';
        this.refresh();
      });
    }
    window.addEventListener('blur', () => this.clear());
  }
  preview(target: Target | null) {
    this.previewKey = target ? keyOf(target) : '';
    this.key = '';
    this.refresh();
  }
  clear() {
    this.key = '';
    this.refresh();
  }
  refresh() {
    const state = this.owner.state();
    const stamp = JSON.stringify([state?.revision, state?.view, state?.sheet]);
    if (stamp !== this.stamp) {
      this.key = '';
      this.previewKey = '';
      this.stamp = stamp;
    }
    if (this.owner.blocked()) this.key = '';
    const key = this.previewKey || this.key;
    const keys = key
      ? linkedKeys(key, state?.view ?? null, state?.object_links ?? [])
      : new Set<string>();
    for (const root of [this.owner.shell.tree, this.owner.shell.svg])
      for (const node of root.querySelectorAll<HTMLElement>('[data-object]'))
        node.classList.toggle('linked-highlight', keys.has(node.dataset.object ?? ''));
  }
}
