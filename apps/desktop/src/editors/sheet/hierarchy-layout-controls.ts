import { distinctChoiceLabels } from '../../shared/controls/choice-labels';
/** Sheet-local positions and explicit identity links; edits never infer electrical ownership. */
import type { HierarchyLayout, HierarchyReview } from '../../bridge/hierarchy-types';
import { element } from '../../shared/controls/ui';
import { dimension, readDimension } from '../../shared/controls/dimensions';
export class HierarchyLayoutControls {
  readonly root = element('div', 'settings-form');
  private row: HierarchyReview | null = null;
  private value: HierarchyLayout = {
    sheet: '',
    scope: null,
    nodes: [],
    cables: [],
    details: [],
    continuations: [],
  };
  private blocked = false;
  constructor(private edited: () => void) {}
  bind(row: HierarchyReview, sheet: string) {
    this.row = row;
    this.value = structuredClone(
      row.layouts.find((l) => l.sheet === sheet) ?? {
        sheet,
        scope: null,
        nodes: [],
        cables: [],
        details: [],
        continuations: [],
      },
    );
    this.render();
  }
  layout() {
    return structuredClone(this.value);
  }
  controls(blocked: boolean) {
    this.blocked = blocked;
    for (const input of this.root.querySelectorAll<
      HTMLInputElement | HTMLSelectElement | HTMLButtonElement
    >('input,select,button'))
      input.disabled = blocked;
  }
  private select(
    label: string,
    value: string,
    options: { id: string; label: string }[],
    change: (v: string) => void,
  ) {
    const input = element('select', 'property-input');
    input.setAttribute('aria-label', label);
    const choices = [
      { id: '', label: label === 'Sheet functional scope' ? 'Project root' : 'None' },
      ...options.filter((o) => o.id !== ''),
      ...(value && !options.some((o) => o.id === value)
        ? [{ id: value, label: 'Unavailable selection' }]
        : []),
    ];
    const names = distinctChoiceLabels(choices.map((c) => c.label));
    for (const [i, item] of choices.entries()) {
      const option = element('option', '', names[i]);
      option.value = item.id;
      input.append(option);
    }
    input.value = value;
    input.addEventListener('change', () => {
      change(input.value);
      this.edited();
    });
    const field = element('label', 'settings-field');
    field.append(element('span', '', label), input);
    return field;
  }
  private coordinate(label: string, value: string, change: (v: string) => void) {
    const input = element('input', 'property-input');
    input.setAttribute('aria-label', label);
    input.value = value;
    input.inputMode = 'decimal';
    input.addEventListener('input', () => {
      change(readDimension(input));
      this.edited();
    });
    const field = element('label', 'settings-field');
    const caption = element('span', '', label);
    field.append(caption, input);
    dimension(input, label, caption);
    return field;
  }
  private action(label: string, run: () => void) {
    const b = element('button', 'plain', label);
    b.addEventListener('click', () => {
      run();
      this.render();
      this.edited();
    });
    return b;
  }
  private visible(layout: HierarchyLayout, port: HierarchyReview['ports'][number]) {
    return (
      layout.scope === port.subsystem ||
      layout.nodes.some((n) => n.target === `subsystem:${port.subsystem}`)
    );
  }
  private render() {
    this.root.replaceChildren();
    if (!this.row) return;
    const row = this.row,
      d = this.value;
    this.root.append(
      this.select(
        'Sheet functional scope',
        d.scope ?? '',
        [{ id: '', label: 'Project root' }, ...row.subsystems],
        (v) => {
          d.scope = v || null;
          this.render();
        },
      ),
    );
    const choices = [
      ...row.devices
        .filter((v) => v.scope === d.scope)
        .map((v) => ({ id: `device:${v.id}`, label: `Device ${v.label}` })),
      ...row.subsystems
        .filter((v) => v.scope === d.scope)
        .map((v) => ({ id: `subsystem:${v.id}`, label: `Subsystem ${v.label}` })),
    ];
    let selected = choices.find((c) => !d.nodes.some((n) => n.target === c.id))?.id ?? '';
    this.root.append(
      this.select('Place occurrence', selected, choices, (v) => {
        selected = v;
      }),
      this.action('Add hierarchy placement', () => {
        if (selected && !d.nodes.some((n) => n.target === selected))
          d.nodes.push({ target: selected, position: ['10000', '10000'] });
      }),
    );
    d.nodes.forEach((n, index) => {
      const box = element('fieldset');
      box.append(
        element(
          'legend',
          '',
          choices.find((c) => c.id === n.target)?.label ?? 'Unavailable occurrence',
        ),
      );
      box.append(
        this.coordinate(`Placement ${index + 1} X µm`, n.position[0], (v) => (n.position[0] = v)),
        this.coordinate(`Placement ${index + 1} Y µm`, n.position[1], (v) => (n.position[1] = v)),
      );
      if (n.target.startsWith('subsystem:')) {
        const subsystem = n.target.slice(10);
        box.append(
          this.select(
            `Placement ${index + 1} detail sheet`,
            d.details.find((l) => l.subsystem === subsystem)?.sheet ?? '',
            row.sheets.filter((s) =>
              row.layouts.some((l) => l.sheet === s.id && l.scope === subsystem),
            ),
            (v) => {
              d.details = d.details.filter((l) => l.subsystem !== subsystem);
              if (v) d.details.push({ subsystem, sheet: v });
            },
          ),
        );
      }
      box.append(
        this.action(`Remove placement ${index + 1} and detail link`, () => {
          d.nodes.splice(index, 1);
          d.details = d.details.filter((l) => n.target !== `subsystem:${l.subsystem}`);
        }),
      );
      this.root.append(box);
    });
    this.root.append(element('h3', '', 'Cable overviews'));
    const cableLabels = distinctChoiceLabels(row.cable_choices.map(([, name]) => name));
    for (const [index, [id]] of row.cable_choices.entries()) {
      const name = cableLabels[index];
      const input = element('input');
      input.type = 'checkbox';
      input.checked = d.cables.some((c) => c.cable === id);
      input.setAttribute('aria-label', `Overview cable ${name}`);
      input.addEventListener('change', () => {
        d.cables = input.checked
          ? [...d.cables, { cable: id, bends: [] }]
          : d.cables.filter((c) => c.cable !== id);
        this.edited();
      });
      const label = element('label', 'settings-field');
      label.append(input, element('span', '', name));
      this.root.append(label);
    }
    this.root.append(element('h3', '', 'Interface continuations'));
    let source =
      row.ports.find((p) => this.visible(d, p) && !d.continuations.some((c) => c.port === p.id))
        ?.id ?? '';
    this.root.append(
      this.select(
        'Continuation source interface',
        source,
        row.ports.filter((p) => this.visible(d, p)),
        (v) => (source = v),
      ),
      this.action('Add continuation', () => {
        if (source && !d.continuations.some((c) => c.port === source))
          d.continuations.push({
            port: source,
            position: ['10000', '60000'],
            sheet: '',
            target_port: '',
          });
      }),
    );
    d.continuations.forEach((c, index) => {
      const box = element('fieldset');
      box.append(
        element(
          'legend',
          '',
          `Continuation ${row.ports.find((p) => p.id === c.port)?.label ?? 'Unavailable interface'}`,
        ),
      );
      box.append(
        this.select(
          `Continuation ${index + 1} sheet`,
          c.sheet,
          row.sheets.filter((s) => s.id !== d.sheet && s.schematic),
          (v) => {
            c.sheet = v;
            this.render();
          },
        ),
      );
      const target = row.layouts.find((l) => l.sheet === c.sheet),
        terminal = row.ports.find((p) => p.id === c.port)?.terminal;
      box.append(
        this.select(
          `Continuation ${index + 1} interface`,
          c.target_port,
          row.ports.filter((p) => target && this.visible(target, p) && p.terminal === terminal),
          (v) => (c.target_port = v),
        ),
      );
      box.append(
        this.coordinate(
          `Continuation ${index + 1} X µm`,
          c.position[0],
          (v) => (c.position[0] = v),
        ),
        this.coordinate(
          `Continuation ${index + 1} Y µm`,
          c.position[1],
          (v) => (c.position[1] = v),
        ),
        this.action(`Remove continuation ${index + 1}`, () => {
          d.continuations.splice(index, 1);
        }),
      );
      this.root.append(box);
    });
    this.controls(this.blocked);
  }
}
