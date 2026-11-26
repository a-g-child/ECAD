import { CableColour } from '../../shared/controls/cable-colour';
import { gauges, nearestGauge } from '../../shared/conductor-gauges';
import { element } from '../../shared/controls/ui';
import { container, subtree, type Part } from './model';
import { hasCoreSlot } from './model';

export function choice(
  label: string,
  options: [string, string][],
  value: string,
  changed: (v: string) => void,
) {
  const s = element('select', 'property-input');
  s.setAttribute('aria-label', label);
  for (const [id, text] of options) s.add(new Option(text, id));
  s.value = value;
  s.onchange = () => changed(s.value);
  return s;
}
export function inspectConstruction(
  inspector: HTMLElement,
  nodes: Part[],
  selected: Set<string>,
  checkpoint: () => void,
  refresh: () => void,
  render: () => void,
) {
  inspector.replaceChildren(element('h3', '', 'Properties'));
  const chosen = nodes.filter((n) => selected.has(n.id)),
    n = chosen[0];
  if (!n) return;
  function field(
    label: string,
    get: (p: Part) => string,
    set: (p: Part, v: string) => void,
    options?: string[],
  ) {
    const wrap = element('label', 'settings-field'),
      input = element('input', 'property-input');
    input.setAttribute('aria-label', label);
    input.value = get(n);
    const mixed = chosen.some((x) => get(x) !== input.value);
    if (mixed) {
      input.value = '';
      input.placeholder = 'Mixed';
    }
    if (options) {
      const dl = element('datalist');
      dl.id = crypto.randomUUID();
      for (const v of options) dl.append(new Option(v));
      input.setAttribute('list', dl.id);
      wrap.append(dl);
    }
    input.onfocus = () => {
      let recorded = false;
      input.oninput = () => {
        if (!recorded) {
          checkpoint();
          recorded = true;
        }
        chosen.forEach((p) => set(p, input.value));
        refresh();
      };
    };
    wrap.append(element('span', '', label), input);
    inspector.append(wrap);
    return input;
  }
  function colourField(
    label: string,
    get: (p: Part) => string,
    set: (p: Part, value: string) => void,
  ) {
    const field = element('div', 'settings-field');
    const picker = new CableColour(label, (value) => {
      checkpoint();
      chosen.forEach((p) => set(p, value));
      refresh();
    });
    picker.set(
      get(n),
      chosen.some((p) => get(p) !== get(n)),
    );
    field.append(element('span', '', label), picker.root);
    inspector.append(field);
  }
  function attr(label: string, key: string, opts?: string[]) {
    field(
      label,
      (p) => p.fields[key] ?? '',
      (p, v) => {
        if (v) p.fields[key] = v;
        else delete p.fields[key];
      },
      opts,
    );
  }
  if (chosen.length === 1) {
    field(
      'Name',
      (p) => p.name,
      (p, v) => (p.name = v),
    );
    const blocked = new Set([n, ...subtree(nodes, n.id)]);
    inspector.append(
      choice(
        'Enclosing element',
        [
          ['', 'Cable construction'],
          ...nodes
            .filter((o) => container(o) && !blocked.has(o))
            .map((o) => [o.id, o.name] as [string, string]),
        ],
        n.parent ?? '',
        (v) => {
          checkpoint();
          n.parent = v || null;
          render();
        },
      ),
    );
  } else inspector.append(element('p', 'settings-note', chosen.length + ' elements selected'));
  if (!chosen.every((p) => p.kind === n.kind)) return;
  if (hasCoreSlot(n)) {
    field(
      'Internal core reference',
      (p) => p.physical.mark,
      (p, v) => (p.physical.mark = v),
    );
    if (n.kind === 'fibre') {
      attr('Fibre type', 'fibre_type', ['Single-mode', 'Multimode']);
      attr('Fibre grade', 'grade', ['OS1', 'OS2', 'OM1', 'OM2', 'OM3', 'OM4', 'OM5']);
    } else {
      const areaInput = field(
        'Conductor area (mm²)',
        (p) => p.physical.area_mm2,
        (p, v) => {
          p.physical.area_mm2 = v;
          delete p.fields.awg;
        },
      );
      const gauge = choice(
        'Nearest AWG',
        [['', 'Unspecified'], ...gauges.map((g) => [g.name, g.name] as [string, string])],
        nearestGauge(Number(areaInput.value))?.name ?? '',
        (v) => {
          checkpoint();
          const area = gauges.find((g) => g.name === v)?.area.toString() ?? '';
          chosen.forEach((p) => {
            p.physical.area_mm2 = area;
            if (v) p.fields.awg = v;
            else delete p.fields.awg;
          });
          render();
        },
      );
      areaInput.addEventListener(
        'input',
        () => (gauge.value = nearestGauge(Number(areaInput.value))?.name ?? ''),
      );
      const gaugeLabel = element('label', 'settings-field');
      gaugeLabel.append(element('span', '', 'Nearest AWG'), gauge);
      inspector.append(gaugeLabel);
    }
    if (n.kind !== 'conductor')
      ['Base colour', 'Stripe colour', 'Second stripe colour'].forEach((label, i) =>
        colourField(
          label,
          (p) => p.physical.colours[i] ?? '',
          (p, v) => {
            const c = p.physical.colours;
            while (c.length < i) c.push('');
            c[i] = v;
            while (c.length && !c.at(-1)) c.pop();
          },
        ),
      );
    if (n.kind !== 'fibre') {
      attr('Conductor material', 'material', ['Copper', 'Aluminium', 'Tinned copper']);
      attr('Construction', 'stranding', ['Solid', 'Stranded']);
      if (n.kind === 'core') attr('Insulation material', 'insulation');
      attr('Role', 'role');
      attr(
        n.kind === 'core' ? 'Insulated outside diameter (mm)' : 'Conductor diameter (mm)',
        'diameter_mm',
      );
      attr('Strand count', 'strands');
    }
  } else {
    if (n.kind === 'screen') {
      attr('Screen type', 'screen_type', ['Braid', 'Foil', 'Spiral', 'Solid']);
      attr('Coverage (%)', 'coverage');
      if (chosen.length === 1)
        inspector.append(
          choice(
            'Electrical bond',
            [
              ['', 'Independent'],
              ...nodes
                .filter((o) => o !== n && ['screen', 'drain'].includes(o.kind) && !o.fields.bond_to)
                .map((o) => [o.id, o.name] as [string, string]),
            ],
            n.fields.bond_to ?? '',
            (v) => {
              checkpoint();
              if (v) n.fields.bond_to = v;
              else delete n.fields.bond_to;
              render();
            },
          ),
        );
    }
    if (n.kind === 'jacket' || n.kind === 'group')
      attr('Profile', 'profile', ['Circular', 'Flat', 'Ribbon']);
    if (n.kind === 'pair') {
      attr('Lay length (mm)', 'lay_mm');
      attr('Twist direction', 'direction', ['Left', 'Right']);
    }
    attr('Thickness (mm)', 'thickness_mm');
    attr('Outside diameter (mm)', 'diameter_mm');
    attr('Material', 'material');
    colourField(
      'Colour',
      (p) => p.fields.colour ?? '',
      (p, v) => {
        if (v) p.fields.colour = v;
        else delete p.fields.colour;
      },
    );
  }
  attr('Description', 'description');
}
