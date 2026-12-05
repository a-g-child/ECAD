import { element, icon } from '../shared/controls/ui';

/** Disclosures keep export variants reachable through the menubar's normal navigation. */
export function reportExportMenu() {
  const group = (label: string) => {
    const toggle = element('button', 'menu-entry');
    toggle.type = 'button';
    toggle.append(icon('chevronRight'), element('span', 'menu-label', label));
    const body = element('div', 'report-export-group');
    const expand = (open: boolean) => {
      toggle.setAttribute('aria-expanded', String(open));
      body.hidden = !open;
    };
    toggle.onclick = () => expand(body.hidden);
    expand(false);
    return { toggle, body, expand };
  };
  const exports = group('Export CSV');
  const wires = group('Wire list');
  exports.body.append(wires.toggle, wires.body);
  return {
    append(popup: HTMLElement) {
      popup.append(exports.toggle, exports.body);
    },
    add(button: HTMLButtonElement, text: string, id: string) {
      const wire = id.startsWith('reports.wires.export');
      const caption = wire
        ? id.endsWith('_numbered')
          ? 'With wire numbers'
          : id.endsWith('_physical')
            ? 'With physical fields'
            : 'Standard'
        : text.replace(/^Export | CSV$/g, '');
      button.querySelector('.menu-label')!.textContent =
        caption[0].toUpperCase() + caption.slice(1);
      (wire ? wires.body : exports.body).append(button);
    },
    reset() {
      exports.expand(false);
      wires.expand(false);
    },
  };
}
