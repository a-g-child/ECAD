/** Explicit continuation after one successful command; recipes never retain preview tokens or new IDs. */
import type { Context, Reply, Snapshot } from '../../bridge/types';
import type { PlacementStart } from './placement-tool';
export interface ContinuationCapture {
  project: string;
  context: Context;
}
export class PlacementContinuation {
  constructor(
    private owner: {
      snapshot: () => Snapshot | null;
      context: () => Context;
      blocked: () => boolean;
      status: (message: string, error?: boolean) => void;
    },
  ) {}
  capture(context = this.owner.context()): ContinuationCapture | null {
    const snapshot = this.owner.snapshot();
    if (
      !snapshot ||
      snapshot.template_editor ||
      snapshot.symbol_editor ||
      JSON.stringify(context.revision) !== JSON.stringify(snapshot.revision)
    )
      return null;
    return { project: snapshot.project_handle, context: structuredClone(context) };
  }
  resume(
    capture: ContinuationCapture | null,
    reply: Reply,
  ): { context: Context; snapshot: Snapshot } | null {
    const snapshot = this.owner.snapshot(),
      committed = reply.snapshot;
    const current = snapshot ? this.owner.context() : null;
    if (
      !capture ||
      !snapshot ||
      !committed ||
      !current ||
      this.owner.blocked() ||
      snapshot.template_editor ||
      snapshot.symbol_editor ||
      snapshot.project_handle !== capture.project ||
      committed.project_handle !== capture.project ||
      JSON.stringify(snapshot.revision) !== JSON.stringify(committed.revision) ||
      snapshot.revision.epoch !== capture.context.revision.epoch ||
      snapshot.revision.sequence === capture.context.revision.sequence ||
      current.view !== capture.context.view ||
      current.sheet !== capture.context.sheet
    ) {
      this.owner.status(
        'Placement finished. Reopen the tool to place another in the current workspace.',
      );
      return null;
    }
    return {
      snapshot,
      context: {
        ...structuredClone(current),
        revision: structuredClone(snapshot.revision),
        selection: [],
        focus: 'canvas',
      },
    };
  }
  symbol(
    initial: PlacementStart | undefined,
    text: string,
    position: [string, string],
    snapshot: Snapshot,
  ): PlacementStart {
    const values = structuredClone(initial ?? { text, position });
    return {
      device: values.device,
      symbol: values.symbol,
      mapping: values.mapping,
      position,
      text: values.device
        ? (snapshot.objects.find((r) => r.target.kind === 'device' && r.target.id === values.device)
            ?.label ?? text)
        : nextDesignation(
            text,
            snapshot.objects.filter((r) => r.target.kind === 'device').map((r) => r.label),
          ),
    };
  }
}
/** Suggest an unused designation without parsing exact digit suffixes as JavaScript numbers. */
export function nextDesignation(previous: string, occupied: string[]): string {
  const match = /^(.*?)(\d+)$/u.exec(previous);
  const prefix = match?.[1] ?? previous;
  let number = match ? BigInt(match[2]) + 1n : 2n;
  const width = match?.[2].length ?? 1;
  const used = new Set(occupied);
  let next = `${prefix}${number.toString().padStart(width, '0')}`;
  while (used.has(next)) {
    number++;
    next = `${prefix}${number.toString().padStart(width, '0')}`;
  }
  return next;
}
