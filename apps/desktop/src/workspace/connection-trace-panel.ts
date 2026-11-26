/** Physical/declared-continuity observations share protected navigation and freshness. */
import type { Context, PhysicalTraceRow, Snapshot, Target } from '../bridge/types';
import type { Shell } from './shell';
import { element } from '../shared/controls/ui';
export class ConnectionTracePanel {
  private report: PhysicalTraceRow | null = null;
  private state = '';
  constructor(
    private owner: {
      shell: Shell;
      snapshot: () => Snapshot | null;
      context: () => Context;
      blocked: () => boolean;
      refresh: (context: Context, mode: 'physical' | 'continuity') => Promise<void>;
      locate: (
        target: Target,
        sheet: string | null,
        revision: Snapshot['revision'],
      ) => Promise<void>;
      status: (message: string, error?: boolean) => void;
    },
  ) {}
  show(report: PhysicalTraceRow) {
    const current = this.owner.snapshot();
    if (
      current?.project_handle !== report.project_handle ||
      JSON.stringify(current.revision) !== JSON.stringify(report.revision)
    ) {
      this.owner.status('The document changed. Trace the selected connection again.', true);
      return;
    }
    this.report = structuredClone(report);
    this.state = '';
    this.owner.shell.reportPane.dataset.report = 'trace';
    this.owner.shell.reportTitle.textContent =
      report.mode === 'continuity' ? 'Continuity trace' : 'Physical connection trace';
    this.owner.shell.reportPane.hidden = false;
    this.sync();
  }
  sync() {
    const { shell } = this.owner;
    if (!this.report || shell.reportPane.hidden || shell.reportPane.dataset.report !== 'trace')
      return;
    const report = this.report;
    const snapshot = this.owner.snapshot();
    const sameProject = snapshot?.project_handle === report.project_handle;
    const current =
      sameProject && JSON.stringify(snapshot?.revision) === JSON.stringify(report.revision);
    const blocked =
      this.owner.blocked() || !!snapshot?.template_editor || !!snapshot?.symbol_editor;
    const state = JSON.stringify([sameProject, current, blocked]);
    if (state === this.state) return;
    this.state = state;
    const note = element(
      'p',
      'inspector-note',
      current
        ? report.mode === 'continuity'
          ? 'Declared continuity · physical wires, terminal bridges, fixed internal links and screens. This is not a simulation of device switching or operating state.'
          : 'Physical attachments only · all terminal branches. Bridges, internal links and screen bonds are excluded.'
        : sameProject
          ? 'The document changed. Refresh this trace to show current connections.'
          : 'A different project is open. Select a connection and start a new trace.',
    );
    const refresh = element('button', 'plain', 'Refresh trace');
    refresh.disabled = !sameProject || blocked;
    refresh.addEventListener('click', () => {
      const next = this.owner.snapshot();
      if (
        this.report !== report ||
        shell.reportPane.hidden ||
        shell.reportPane.dataset.report !== 'trace' ||
        this.owner.blocked() ||
        !next ||
        next.template_editor ||
        next.symbol_editor ||
        next.project_handle !== report.project_handle
      )
        return;
      // Refresh the original physical seed, never whichever object is now selected.
      void this.owner.refresh(
        {
          ...this.owner.context(),
          revision: next.revision,
          selection: [report.seed],
          view: null,
          sheet: null,
          focus: 'workspace',
        },
        report.mode ?? 'physical',
      );
    });
    shell.reportBody.replaceChildren(note, refresh);
    if (!current) return;
    if (report.mode === 'continuity')
      shell.reportBody.append(element('h3', '', 'Physical objects'));
    shell.reportBody.append(this.rows(report, report.members, blocked));
    if (report.mode === 'continuity') {
      shell.reportBody.append(element('h3', '', 'Declared relationships'));
      if (!report.relations?.length)
        shell.reportBody.append(
          element(
            'p',
            'inspector-note',
            'No bridges, fixed internal links or screens in this component.',
          ),
        );
      for (const relation of report.relations ?? []) {
        const section = element('section');
        section.dataset.continuityRelation = relation.key;
        section.dataset.relationKind = relation.kind;
        section.title = relation.key;
        section.append(
          element('h4', '', relation.label),
          element('p', 'inspector-note', relation.detail),
          this.rows(report, relation.participants, blocked, true),
        );
        shell.reportBody.append(section);
      }
    }
  }
  private rows(
    report: PhysicalTraceRow,
    members: PhysicalTraceRow['members'],
    blocked: boolean,
    participants = false,
  ) {
    const { shell } = this.owner;
    const table = element('table');
    for (const member of members) {
      const row = element('tr');
      row.dataset[participants ? 'traceParticipant' : 'traceMember'] =
        `${member.target.kind}:${member.target.id}`;
      row.title = `${member.target.kind}:${member.target.id}`;
      row.append(element('td', '', member.label), element('td', '', member.detail));
      const links = element('td');
      const link = (label: string, target: Target, sheet: string | null) => {
        const button = element('button', 'plain', label);
        button.disabled = blocked;
        button.addEventListener('click', () => {
          const next = this.owner.snapshot();
          if (
            this.report !== report ||
            shell.reportPane.hidden ||
            shell.reportPane.dataset.report !== 'trace' ||
            this.owner.blocked() ||
            !next ||
            next.template_editor ||
            next.symbol_editor ||
            next.project_handle !== report.project_handle ||
            JSON.stringify(next.revision) !== JSON.stringify(report.revision)
          )
            return;
          void this.owner.locate(target, sheet, report.revision);
        });
        links.append(button);
      };
      link(
        participants && member.target.kind === 'cable'
          ? 'Inspect owning cable'
          : member.locations.length
            ? 'Inspect electrical object'
            : 'Inspect · no sheet placement',
        member.target,
        null,
      );
      for (const location of member.locations)
        link(`Locate on ${location.label}`, location.target, location.sheet);
      row.append(links);
      table.append(row);
    }
    return table;
  }
}
