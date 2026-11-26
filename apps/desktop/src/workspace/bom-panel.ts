/** Actual equipment and exact-revision quantities; stale/pending callbacks never export or navigate. */
import type { Context, Reply, Snapshot, Target } from '../bridge/types';
import type { Shell } from './shell';
import { element } from '../shared/controls/ui';
export type BomReport = NonNullable<Reply['bom']>;
export class BomPanel {
  private report: BomReport | null = null;
  private state = '';
  constructor(
    private owner: {
      shell: Shell;
      snapshot: () => Snapshot | null;
      context: () => Context;
      blocked: () => boolean;
      invoke: (id: string, context: Context) => Promise<void>;
      locate: (
        target: Target,
        sheet: string | null,
        revision: Snapshot['revision'],
      ) => Promise<void>;
      status: (message: string, error?: boolean) => void;
    },
  ) {}
  show(report: BomReport) {
    const s = this.owner.snapshot();
    if (
      s?.project_handle !== report.project_handle ||
      JSON.stringify(s.revision) !== JSON.stringify(report.revision)
    ) {
      this.owner.status('The document changed. Open the bill of materials again.', true);
      return;
    }
    this.report = structuredClone(report);
    this.state = '';
    this.owner.shell.reportPane.dataset.report = 'bom';
    this.owner.shell.reportPane.hidden = false;
    this.sync();
  }
  sync() {
    const { shell } = this.owner,
      report = this.report,
      s = this.owner.snapshot();
    if (!report || shell.reportPane.hidden || shell.reportPane.dataset.report !== 'bom') return;
    const sameProject = s?.project_handle === report.project_handle;
    const fresh = sameProject && JSON.stringify(s?.revision) === JSON.stringify(report.revision);
    const blocked = this.owner.blocked() || !!s?.template_editor || !!s?.symbol_editor;
    const state = JSON.stringify([sameProject, fresh, blocked]);
    if (state === this.state) return;
    this.state = state;
    const live = (currentRequired = true) => {
      const next = this.owner.snapshot();
      return (
        this.report === report &&
        !shell.reportPane.hidden &&
        shell.reportPane.dataset.report === 'bom' &&
        !this.owner.blocked() &&
        !next?.template_editor &&
        !next?.symbol_editor &&
        next?.project_handle === report.project_handle &&
        (!currentRequired || JSON.stringify(next.revision) === JSON.stringify(report.revision))
      );
    };
    shell.reportTitle.textContent =
      report.kind === 'devices' ? 'Device bill of materials' : 'Cable bill of materials';
    const note = element(
      'p',
      'inspector-note',
      fresh
        ? `${report.rows.length} actual ${report.kind === 'devices' ? 'device occurrences' : 'cable assemblies (not purchase lengths)'}. Unassigned equipment is retained. Checked declarations are not certification.`
        : sameProject
          ? 'The document changed. Refresh this BOM before exporting or inspecting its rows.'
          : 'A different project is open. Start a new bill of materials.',
    );
    const actions = element('div', 'report-actions');
    const button = (label: string, id: string, currentRequired = true) => {
      const b = element('button', 'plain', label);
      b.disabled = blocked || !sameProject || (currentRequired && !fresh);
      b.addEventListener('click', () => {
        if (!live(currentRequired)) return;
        const context = {
          ...this.owner.context(),
          revision: currentRequired ? report.revision : this.owner.snapshot()!.revision,
          selection: [],
          focus: 'workspace',
        };
        void this.owner.invoke(id, context);
      });
      actions.append(b);
    };
    button('Refresh BOM', `reports.bom.${report.kind}`, false);
    button(
      'Export BOM CSV',
      report.kind === 'devices' ? 'reports.bom.export_devices' : 'reports.bom.export_cables',
    );
    if (report.kind === 'cables') button('Export core mapping CSV', 'reports.bom.export_cores');
    const table = element('table');
    const row = (table: HTMLTableElement, values: string[], heading = false) => {
      const tr = element('tr');
      for (const value of values) {
        const td = element(heading ? 'th' : 'td', '', value);
        td.title = value;
        tr.append(td);
      }
      table.append(tr);
      return tr;
    };
    const quantities = element('table');
    quantities.setAttribute('aria-label', 'Quantities by exact part revision');
    row(
      quantities,
      [
        'Manufacturer',
        'Order code',
        'Exact part revision',
        report.kind === 'devices' ? 'Devices' : 'Assemblies',
      ],
      true,
    );
    for (const q of report.quantities)
      row(quantities, [q.manufacturer, q.order_code, q.source, q.count]);
    table.setAttribute('aria-label', 'Actual BOM occurrences');
    row(
      table,
      [
        'Occurrence',
        'Scope',
        'Manufacturer',
        'Order code',
        'Exact part revision',
        'Status',
        'Details',
        'Actions',
      ],
      true,
    );
    for (const r of report.rows) {
      const tr = row(table, [
        r.designation,
        r.scope,
        r.manufacturer || 'Unassigned',
        r.order_code || '—',
        r.source || '—',
        r.status,
      ]);
      tr.dataset.bomObject = `${r.target.kind}:${r.target.id}`;
      tr.firstElementChild!.setAttribute(
        'title',
        `${r.designation} · ${r.target.kind} ${r.target.id}`,
      );
      const details = element('details');
      details.append(element('summary', '', `Mapping and findings (${r.details.length})`));
      const list = element('ul');
      for (const text of r.details) list.append(element('li', '', text));
      details.append(list);
      const detailCell = element('td');
      detailCell.append(details);
      tr.append(detailCell);
      const inspect = element('button', 'plain', 'Inspect');
      inspect.title = `Inspect ${r.designation} · ${r.target.id}`;
      inspect.disabled = blocked || !fresh;
      inspect.addEventListener('click', () => {
        if (live()) void this.owner.locate(r.target, null, report.revision);
      });
      const cell = element('td');
      cell.append(inspect);
      tr.append(cell);
    }
    const quantityGroup = element('details');
    quantityGroup.append(
      element('summary', '', `Quantities by exact part revision (${report.quantities.length})`),
      report.quantities.length
        ? quantities
        : element('p', 'inspector-note', 'No manufacturer parts assigned.'),
    );
    shell.reportBody.replaceChildren(
      note,
      actions,
      quantityGroup,
      element('h3', '', 'Actual occurrences'),
      report.rows.length
        ? table
        : element('p', 'inspector-note', 'No occurrences in this project.'),
    );
  }
}
