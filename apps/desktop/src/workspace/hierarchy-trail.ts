/** A visit trail is navigation history, never inferred subsystem parentage or the first matching sheet. */
import type { Snapshot } from '../bridge/types';
export function hierarchyTrail(snapshot: Snapshot, sheet: string) {
  const steps = snapshot.hierarchy_trail ?? [];
  const result: { id: string; label: string; steps: number }[] = [];
  let target = sheet;
  for (let index = steps.length - 1; index >= 0; index--) {
    const step = steps[index];
    if (!step.source || !step.destination || step.destination.id !== target) break;
    if (!result.length) result.unshift({ ...step.destination, steps: 0 });
    result.unshift({ ...step.source, steps: result.length });
    target = step.source.id;
  }
  // Distance from the current sheet, including legitimate repeated visits/cycles.
  return result.map((row, index) => ({ ...row, steps: result.length - index - 1 }));
}
