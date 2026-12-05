/** Electrical report tables stay inside shell-owned bounds. */
import type { DiagnosticsRow, Target } from './bridge/types';
import type { Shell } from './workspace/shell';
import { element } from './shared/controls/ui';
export function renderReport(shell: Shell, rows: string[][]) {
  shell.reportPane.dataset.report = 'connections';
  shell.reportTitle.textContent = 'Connection table';
  shell.reportBody.replaceChildren();
  const table = element('table');
  for (const [index, row] of rows.entries()) {
    const tr = element('tr');
    for (const value of row) {
      const cell = element(index === 0 ? 'th' : 'td', '', value);
      cell.title = value;
      tr.append(cell);
    }
    table.append(tr);
  }
  shell.reportBody.append(table);
  shell.reportPane.hidden = false;
}

/** Each link retains typed identities and the original revision, including unplaced objects. */
export function renderDiagnostics(
  shell: Shell,
  report: DiagnosticsRow,
  locate: (target: Target, sheet: string | null, revision: DiagnosticsRow['revision']) => void,
  refreshAction: () => void,
  review: (
    action: 'drawing.conductor.termination' | 'project.cables.edit',
    target: Target,
    revision: DiagnosticsRow['revision'],
  ) => void,
) {
  shell.reportPane.dataset.report = 'diagnostics';
  shell.reportTitle.textContent = 'Project diagnostics';
  const note = element(
    'p',
    'inspector-note',
    'Draft information · free ends, unconnected terminals and empty cables are valid unfinished or spare content.',
  );
  const refresh = element('button', 'plain', 'Refresh diagnostics');
  refresh.dataset.action = 'reports.diagnostics';
  refresh.addEventListener('click', refreshAction);
  const table = element('table');
  for (const draft of report.drafts) {
    const row = element('tr');
    row.dataset.diagnostic = `${draft.target.kind}:${draft.target.id}`;
    row.dataset.diagnosticKind = draft.kind;
    row.append(
      element(
        'td',
        '',
        draft.kind === 'overview_mismatch' ? draft.message : `Draft · ${draft.message}`,
      ),
    );
    const links = element('td');
    for (const location of draft.locations) {
      const button = element('button', 'plain', `Locate on ${location.label}`);
      button.addEventListener('click', () =>
        locate(location.target, location.sheet, report.revision),
      );
      links.append(button);
    }
    const inspect = element(
      'button',
      'plain',
      draft.locations.length ? 'Inspect electrical object' : 'Inspect · no sheet placement',
    );
    inspect.addEventListener('click', () => locate(draft.target, null, report.revision));
    links.append(inspect);
    if (draft.target.kind === 'conductor') {
      const endpoints = element('button', 'plain', 'Review wire endpoints');
      endpoints.dataset.diagnosticAction = 'drawing.conductor.termination';
      endpoints.addEventListener('click', () =>
        review('drawing.conductor.termination', draft.target, report.revision),
      );
      links.append(endpoints);
    }
    if (draft.cable) {
      const target = draft.cable;
      const cable = element('button', 'plain', 'Review cable');
      cable.dataset.diagnosticAction = 'project.cables.edit';
      cable.addEventListener('click', () => review('project.cables.edit', target, report.revision));
      links.append(cable);
    }
    row.append(links);
    table.append(row);
  }
  shell.reportBody.replaceChildren(
    note,
    element(
      'p',
      'inspector-note',
      `${report.counts.unconnected_terminals} unconnected terminal(s) · ${report.counts.free_ends} free end(s), including ${report.counts.unterminated_conductors} conductor(s) with both ends free · ${report.counts.empty_cables} empty cable(s).`,
    ),
    refresh,
    report.drafts.length
      ? table
      : element(
          'p',
          'inspector-note',
          'No unconnected terminals, free conductor ends or empty cables.',
        ),
  );
  shell.reportPane.hidden = false;
}
