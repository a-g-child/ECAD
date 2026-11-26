/** Pick a reference projected from the retained symbol body within the captured pointer tolerance. */
import { positionSnapMarker } from '../../shared/drawing/snap-marker';
import type { Revision, SymbolEditorRow } from '../../bridge/types';
import type { SymbolPoint } from './symbol-shape-tool';

export class SymbolArtworkSnap {
  private hint = document.createElement('span');
  private marker = document.createElementNS('http://www.w3.org/2000/svg', 'path');
  private feedback: {
    label: string;
    kind: string;
    position: [string, string];
    sources: ReadonlySet<string>;
  } | null = null;

  private targets: string[] = [];
  private preferred: string | null = null;
  private acquired: { definition: string; revision: Revision; key: string } | null = null;
  private pointer: PointerEvent | null = null;

  constructor(private svg: SVGSVGElement) {
    this.marker.classList.add('snap-marker', 'symbol-snap-marker');
    this.hint.className = 'symbol-snap-hint';
    this.hint.hidden = true;
    svg.after(this.hint);
    svg.addEventListener(
      'pointermove',
      (event) => {
        this.pointer = event;
      },
      true,
    );
    svg.addEventListener('pointerleave', () => this.clear());
  }

  clear() {
    if (this.feedback) {
      this.feedback = null;
      this.paint();
    }
    this.targets = [];
    this.preferred = null;
    this.acquired = null;
  }

  cycle(event: KeyboardEvent) {
    const direction = event.key === ']' ? 1 : event.key === '[' ? -1 : 0;
    if (
      !direction ||
      event.isComposing ||
      event.altKey ||
      event.ctrlKey ||
      event.metaKey ||
      this.targets.length < 2 ||
      !this.pointer ||
      (event.target !== this.svg && event.target !== this.svg.parentElement)
    )
      return false;
    const current = this.preferred ? this.targets.indexOf(this.preferred) : 0;
    const count = this.targets.length;
    this.preferred = this.targets[(current + direction + count) % count];
    event.preventDefault();
    event.stopPropagation();
    // Refresh the current tool's preview, including during a captured drag.
    this.svg.dispatchEvent(new PointerEvent('pointermove', this.pointer));
    return true;
  }

  resolve(
    point: SymbolPoint,
    view: SymbolEditorRow | null,
    excluded: readonly string[] = [],
  ): SymbolPoint {
    const capture = point.grid;
    type Reference = SymbolEditorRow['snap_points'][number];
    const candidates: { ref: Reference; distance: bigint }[] = [];
    if (view && capture && !capture.suppressed) {
      const tolerance = BigInt(capture.tolerance_um);
      const limit = tolerance ** 2n;
      // The shared capture radius is 8 px. Allow a held point to drift up to 12 px
      // while there is no replacement in range. Revalidate it against the current body.
      const release = ((tolerance * 3n) / 2n) ** 2n;
      const current = this.acquired;
      const held =
        current?.definition === view.definition &&
        current.revision.epoch === view.revision.epoch &&
        current.revision.sequence === view.revision.sequence
          ? current.key
          : null;
      const retained: typeof candidates = [];
      const x = BigInt(point[0]),
        y = BigInt(point[1]);
      for (const ref of view.snap_points) {
        if (excluded.includes(ref.artwork) || (ref.other && excluded.includes(ref.other))) continue;
        const distance = (x - BigInt(ref.position[0])) ** 2n + (y - BigInt(ref.position[1])) ** 2n;
        if (distance <= limit) candidates.push({ ref, distance });
        else if (held && distance <= release && ref.position.join(',') === held)
          retained.push({ ref, distance });
      }
      if (!candidates.length) candidates.push(...retained);
    }
    candidates.sort((a, b) => {
      // As on the sheet, an endpoint within reach takes precedence over other references.
      const priority = Number(b.ref.kind === 'Endpoint') - Number(a.ref.kind === 'Endpoint');
      if (priority) return priority;
      if (a.distance !== b.distance) return a.distance < b.distance ? -1 : 1;
      if (a.ref.kind !== b.ref.kind) return a.ref.kind < b.ref.kind ? -1 : 1;
      return a.ref.artwork < b.ref.artwork ? -1 : Number(a.ref.artwork !== b.ref.artwork);
    });
    if (!candidates.length) {
      this.clear();
      return point;
    }
    const locations = new Map<
      string,
      { position: [string, string]; kinds: Set<Reference['kind']>; sources: Set<string> }
    >();
    for (const { ref } of candidates) {
      const key = ref.position.join(',');
      let location = locations.get(key);
      if (!location) {
        location = { position: ref.position, kinds: new Set(), sources: new Set() };
        locations.set(key, location);
      }
      location.kinds.add(ref.kind);
      location.sources.add(ref.artwork);
      if (ref.other) location.sources.add(ref.other);
    }
    this.targets = [...locations.keys()];
    if (this.preferred && !locations.has(this.preferred)) this.preferred = null;
    const key = this.preferred ?? this.targets[0];
    const { position, kinds, sources } = locations.get(key)!;
    this.acquired = view ? { definition: view.definition, revision: view.revision, key } : null;
    const hint =
      this.targets.length > 1
        ? ` · ${this.targets.indexOf(key) + 1}/${this.targets.length} · [ ] cycle`
        : '';
    const [kind] = kinds;
    this.show([...kinds].join(' · ') + hint, position, sources, kind);
    return [...position];
  }

  show(
    label: string,
    position: [string, string],
    sources: ReadonlySet<string> = new Set(),
    kind = label,
  ) {
    this.feedback = { label, kind, position, sources };
    this.paint();
  }

  /** The preview redraw replaces the artwork nodes. Reapply the transient feedback to them. */
  paint() {
    const feedback = this.feedback;
    for (const node of this.svg.querySelectorAll<SVGElement>(
      feedback ? '.drafting-vector[data-symbol-artwork]' : '[data-snap-source]',
    )) {
      node.toggleAttribute(
        'data-snap-source',
        !!feedback?.sources.has(node.dataset.symbolArtwork!),
      );
    }
    const matrix = this.svg.getScreenCTM();
    const x = Number(feedback?.position[0]) / 1000;
    const y = Number(feedback?.position[1]) / 1000;
    if (!feedback || !matrix || !positionSnapMarker(this.marker, matrix, x, y, feedback.kind)) {
      this.marker.remove();
      this.hint.hidden = true;
      return;
    }
    if (!this.marker.isConnected) this.svg.append(this.marker);
    const screen = new DOMPoint(x, y).matrixTransform(matrix);
    this.hint.style.left = `${screen.x + 10}px`;
    this.hint.style.top = `${screen.y + 10}px`;
    this.hint.textContent = feedback.label;
    this.hint.hidden = false;
  }
}
