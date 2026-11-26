/** Schematic cross-section, with exact engineering values kept separate from swatch colours. */
import { CableColour } from './cable-colour';
import { element } from './ui';
import { propertySection } from './property-sections';
import './core-cross-section.css';
export interface CorePhysical {
  mark: string;
  colours: string[];
  area_mm2: string;
}
const blank = (): CorePhysical => ({ mark: '', colours: [], area_mm2: '' });
export function coreSlots(count: string) {
  const n = Number(count);
  return Array.from({ length: Number.isInteger(n) && n >= 1 && n <= 128 ? n : 0 }, (_, i) =>
    String(i + 1),
  );
}
export class CoreCrossSection {
  readonly root = propertySection('Core cross-section');
  private jacket = element('div', 'core-jacket');
  private picker = element('select', 'property-input');
  private inputs: HTMLInputElement[] = [];
  private shades: CableColour[] = [];
  private keys: string[] = [];
  private data: Record<string, CorePhysical> = {};
  private dots: HTMLButtonElement[] = [];
  private locked = false;
  constructor(changed: () => void) {
    this.picker.setAttribute('aria-label', 'Selected core');
    this.picker.onchange = () => this.select(this.picker.selectedIndex);
    this.root.append(this.jacket, this.picker);
    for (const [i, label] of [
      'Internal core reference',
      'Conductor area (mm²)',
      'Base colour',
      'Stripe colour',
      'Second stripe colour',
    ].entries()) {
      if (i >= 2) {
        const field = element('div', 'settings-field');
        const picker = new CableColour(label, (value) => {
          const n = this.picker.selectedIndex;
          if (n < 0 || this.locked) return;
          const key = this.keys[n];
          const core = this.data[key] ?? blank();
          const shades = [...core.colours];
          while (shades.length < i - 2) shades.push('');
          shades[i - 2] = value;
          while (shades.length && !shades.at(-1)) shades.pop();
          this.data[key] = { ...core, colours: shades };
          this.paint(n);
          changed();
        });
        this.shades.push(picker);
        field.append(element('span', '', label), picker.root);
        this.root.append(field);
        continue;
      }
      const field = element('label', 'settings-field'),
        input = element('input', 'property-input');
      if (i === 1) input.inputMode = 'decimal';
      this.inputs.push(input);
      field.append(element('span', '', label), input);
      this.root.append(field);
      input.oninput = () => {
        const n = this.picker.selectedIndex;
        if (n < 0) return;
        const [mark, area] = this.inputs.map((input) => input.value);
        this.data[this.keys[n]] = {
          mark,
          area_mm2: area,
          colours: this.data[this.keys[n]]?.colours ?? [],
        };
        this.paint(n);
        changed();
      };
    }
  }
  bind(keys: string[], data: Record<string, CorePhysical>) {
    this.data = { ...data };
    this.setKeys(keys);
  }
  setKeys(keys: string[]) {
    const selected = this.picker.value;
    this.keys = keys;
    this.picker.replaceChildren();
    this.jacket.replaceChildren();
    this.dots = [];
    // Equal-diameter cores on concentric rings, from the outside in.
    let rings = 1;
    while (1 + 3 * rings * (rings + 1) < keys.length) rings++;
    let index = 0;
    for (let ring = rings; ring >= 0 && index < keys.length; ring--) {
      const count = Math.min(keys.length - index, Math.max(1, 6 * ring));
      const radius = keys.length === 1 ? 0 : (ring * 92) / (2 * rings + 1);
      for (let j = 0; j < count; j++, index++) {
        const n = index,
          button = element('button', 'core-dot'),
          angle = (2 * Math.PI * j) / count - Math.PI / 2;
        button.type = 'button';
        button.style.left = 50 + radius * Math.cos(angle) + '%';
        button.style.top = 50 + radius * Math.sin(angle) + '%';
        button.style.width = (keys.length === 1 ? 48 : 84 / (2 * rings + 1)) + '%';
        button.onclick = () => this.select(n);
        this.jacket.append(button);
        this.dots.push(button);
        this.picker.add(new Option('', keys[n]));
        this.paint(n);
      }
    }
    this.select(Math.max(0, keys.indexOf(selected)));
  }
  private paint(n: number) {
    const core = this.data[this.keys[n]] ?? blank(),
      dot = this.dots[n];
    const label = ['Core ' + (n + 1), core.mark, core.colours.join('/')]
      .filter(Boolean)
      .join(' · ');
    dot.title = label;
    dot.setAttribute('aria-label', label);
    dot.replaceChildren(element('span', '', core.mark || String(n + 1)));
    this.picker.options[n].text = label;
    const [base, stripe, second] = core.colours.map((c) =>
      CSS.supports('color', c) ? c : 'var(--muted)',
    );
    dot.style.backgroundColor = base || 'var(--surface)';
    dot.style.backgroundImage = second
      ? `linear-gradient(125deg, transparent 30%, ${stripe} 30% 44%, ${second} 44% 58%, transparent 58%)`
      : stripe
        ? `linear-gradient(125deg, transparent 35%, ${stripe} 35% 62%, transparent 62%)`
        : '';
  }
  private select(n: number) {
    this.picker.selectedIndex = n;
    this.dots.forEach((b, i) => b.setAttribute('aria-pressed', String(i === n)));
    const p = this.data[this.keys[n]] ?? blank();
    [p.mark, p.area_mm2].forEach((v, i) => (this.inputs[i].value = v));
    this.shades.forEach((s, i) => s.set(p.colours[i] ?? ''));
    this.controls(this.locked);
  }
  controls(locked: boolean) {
    this.locked = locked;
    this.shades.forEach((s) => (s.root.inert = locked || !this.keys.length));
    this.inputs.forEach((i) => (i.disabled = locked || !this.keys.length));
    this.picker.disabled = !this.keys.length;
    this.dots.forEach((b) => (b.disabled = false));
  }
  value() {
    return Object.fromEntries(this.keys.filter((k) => this.data[k]).map((k) => [k, this.data[k]]));
  }
}
