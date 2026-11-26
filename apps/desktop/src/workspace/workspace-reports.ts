/** Compose the shared engineering report surface and its captured navigation/dispatch adapters. */
import type { Context, Snapshot, Target } from '../bridge/types';
import type { Shell } from './shell';
import { ConnectionTracePanel } from './connection-trace-panel';
import { BomPanel } from './bom-panel';
export class WorkspaceReports {
  readonly trace: ConnectionTracePanel;
  readonly bom: BomPanel;
  constructor(owner: {
    shell: Shell;
    snapshot: () => Snapshot | null;
    context: () => Context;
    blocked: () => boolean;
    run: (operation: () => Promise<void>) => Promise<void>;
    dispatch: (id: string, context: Context) => Promise<void>;
    locate: (target: Target, sheet: string | null, revision: Snapshot['revision']) => Promise<void>;
    status: (message: string, error?: boolean) => void;
  }) {
    this.trace = new ConnectionTracePanel({
      ...owner,
      refresh: (captured, mode) =>
        owner.run(() =>
          owner.dispatch(mode === 'continuity' ? 'reports.continuity' : 'reports.trace', captured),
        ),
    });
    this.bom = new BomPanel({
      ...owner,
      invoke: (id, context) => owner.run(() => owner.dispatch(id, context)),
    });
  }
  sync() {
    this.trace.sync();
    this.bom.sync();
  }
}
