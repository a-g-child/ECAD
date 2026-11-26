import type { CorePhysical } from '../../shared/controls/core-cross-section';
export const kinds = {
  core: 'Core',
  fibre: 'Optical fibre',
  conductor: 'Bare conductor',
  group: 'Bundle',
  pair: 'Twisted pair',
  screen: 'Screen',
  jacket: 'Jacket',
  insulation: 'Insulation',
  dielectric: 'Dielectric',
  drain: 'Drain wire',
  filler: 'Filler',
  separator: 'Separator',
  armour: 'Armour',
};
export type Kind = keyof typeof kinds;
export interface Layer {
  id: string;
  parent: string | null;
  kind: Kind;
  name: string;
  slot: number | null;
  fields: Record<string, string>;
}
export interface Part extends Layer {
  physical: CorePhysical;
}
export const hasCoreSlot = (n: Layer) =>
  n.kind === 'core' || n.kind === 'conductor' || n.kind === 'fibre';
export const container = (n: Part) =>
  !['core', 'conductor', 'fibre', 'drain', 'filler'].includes(n.kind);
export function part(kind: Kind, parent: string | null, name = kinds[kind]): Part {
  return {
    id: crypto.randomUUID(),
    kind,
    parent,
    name,
    slot: null,
    fields: {},
    physical: { mark: '', colours: [], area_mm2: '' },
  };
}
export function legacy(count: number, values: Record<string, CorePhysical>): Part[] {
  const jacket = part('jacket', null, 'Outer jacket');
  jacket.id = 'jacket';
  return [
    jacket,
    ...Array.from({ length: count }, (_, i) => {
      const core = part('core', jacket.id, 'Core ' + (i + 1));
      core.id = 'core-' + (i + 1);
      core.physical = structuredClone(values[i + 1] ?? core.physical);
      return core;
    }),
  ];
}
export const presets = [
  'Circular multicore',
  'Screened multicore',
  'Twisted pair',
  'Custom',
  'Flat multicore',
  'Ribbon cable',
  'Screened twisted pair',
  'Individually screened pairs',
  'Coaxial',
  'Triaxial',
  'Hybrid power and video',
];
export function preset(name: string): Part[] {
  const parts: Part[] = [];
  const add = (k: Kind, parent: Part | null, label: string = kinds[k]) => {
    const n = part(k, parent?.id ?? null, label);
    parts.push(n);
    return n;
  };
  const outer = add('jacket', null, 'Outer jacket');
  outer.fields.profile = ['Flat multicore', 'Ribbon cable'].includes(name) ? 'Flat' : 'Circular';
  const core = (p: Part, colour: string) => {
    const index = parts.filter(hasCoreSlot).length + 1;
    const c = add('core', p, 'Core ' + index);
    c.physical.mark = String(index);
    c.physical.colours = [colour];
    return c;
  };
  const pair = (p: Part, index: number) => {
    const g = add('pair', p, 'Pair ' + index);
    core(g, index === 1 ? 'Blue' : 'Orange');
    core(g, 'White');
  };
  const coax = (p: Part) => {
    const c = add(
      'conductor',
      add('dielectric', add('screen', p, 'Inner screen')),
      'Centre conductor',
    );
    c.physical.mark = String(parts.filter(hasCoreSlot).length);
  };
  if (name === 'Custom') return parts;
  if (name === 'Twisted pair') pair(outer, 1);
  else if (name === 'Screened multicore') {
    const screen = add('screen', outer, 'Overall screen');
    for (const colour of ['Brown', 'Blue', 'Green']) core(screen, colour);
  } else if (name === 'Coaxial') coax(outer);
  else if (name === 'Triaxial') coax(add('insulation', add('screen', outer, 'Outer screen')));
  else if (name === 'Screened twisted pair') pair(add('screen', outer, 'Overall screen'), 1);
  else if (name === 'Individually screened pairs') {
    const s = add('screen', outer, 'Overall screen');
    for (let i = 1; i <= 3; i++) pair(add('screen', s, 'Pair screen ' + i), i);
  } else if (name === 'Hybrid power and video') {
    core(outer, 'Brown');
    core(outer, 'Blue');
    pair(add('screen', outer, 'Data screen'), 1);
    coax(add('group', outer, 'Video'));
  } else
    for (const c of name === 'Ribbon cable'
      ? ['Red', ...Array(9).fill('Grey')]
      : ['Brown', 'Blue', 'Green'])
      core(outer, c);
  return parts;
}
export function subtree(nodes: Part[], id: string): Part[] {
  return nodes.filter((n) => n.parent === id).flatMap((n) => [n, ...subtree(nodes, n.id)]);
}
export function problem(nodes: Part[]): string {
  const cores = nodes.filter(hasCoreSlot);
  if (!cores.length || cores.length > 128) return 'Define between 1 and 128 cores.';
  if (nodes.length > 512) return 'Use at most 512 construction elements.';
  const marks = new Set<string>();
  for (const n of nodes) {
    if (!n.name.trim()) return 'Give every element a name.';
    if (
      n.kind === 'pair' &&
      subtree(nodes, n.id).filter((p) => hasCoreSlot(p) && p.kind !== 'fibre').length !== 2
    )
      return n.name + ' needs two cores.';
    for (const key of ['thickness_mm', 'diameter_mm', 'lay_mm', 'coverage']) {
      const v = n.fields[key];
      if (
        v &&
        (!/^\d+(\.\d+)?$/.test(v) ||
          !Number.isFinite(Number(v)) ||
          Number(v) <= 0 ||
          (key === 'coverage' && Number(v) > 100))
      )
        return 'Check dimensions and coverage for ' + n.name + '.';
    }
    if (n.fields.strands && (!/^\d+$/.test(n.fields.strands) || Number(n.fields.strands) < 1))
      return 'Enter a positive whole strand count.';
    const p = n.physical;
    if (p.mark && marks.has(p.mark)) return 'Duplicate core reference ' + p.mark + '.';
    if (p.mark) marks.add(p.mark);
    if (p.area_mm2 && (!/^\d+(\.\d{1,6})?$/.test(p.area_mm2) || Number(p.area_mm2) <= 0))
      return 'Enter a positive area in mm² with up to six decimal places.';
    if (p.colours.some((c) => !c.trim()) || new Set(p.colours).size !== p.colours.length)
      return 'Set a base colour and distinct stripe colours.';
    if (n.fields.bond_to && !nodes.some((o) => o.id === n.fields.bond_to && !o.fields.bond_to))
      return 'Choose an independent screen or drain wire for the bond.';
  }
  return '';
}
