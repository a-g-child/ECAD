import { propertySection } from '../../shared/controls/property-sections';
import { commandButton, element } from '../../shared/controls/ui';
import type { CorePhysical } from '../../shared/controls/core-cross-section';
import { editConstruction } from './editor';
import { legacy, type Layer, type Part } from './model';
import { hasCoreSlot } from './model';
import { graphic } from './views';
export class LibraryConstruction {
  readonly root = propertySection('Cable construction', true);
  private summary = element('span', 'settings-note');
  private preview = element('div', 'construction-thumbnail');
  private edit = commandButton('Edit construction', 'cable', 'Edit construction…');
  private layers: Layer[] = [];
  private physical: Record<string, CorePhysical> = {};
  constructor(
    private count: HTMLInputElement,
    private changed: () => void,
  ) {
    this.root.append(this.preview, this.summary, this.edit);
    this.count.addEventListener('input', () => this.refresh());
    this.edit.onclick = () =>
      editConstruction(this.parts(), (nodes) => {
        let slot = 0;
        this.physical = {};
        this.layers = nodes.map(({ physical, ...node }) => {
          node.slot = hasCoreSlot(node) ? ++slot : null;
          if (node.slot) this.physical[node.slot] = physical;
          return node;
        });
        this.count.value = String(slot);
        this.count.readOnly = true;
        this.count.dispatchEvent(new Event('input'));
        this.changed();
        this.refresh();
      });
  }
  bind(layers: Layer[], physical: Record<string, CorePhysical>) {
    this.layers = structuredClone(layers);
    this.physical = structuredClone(physical);
    this.count.readOnly = !!layers.length;
    this.refresh();
  }
  value() {
    const physical = Object.fromEntries(
      Object.entries(this.physical).filter(([k]) => Number(k) <= Number(this.count.value)),
    );
    return { layers: this.layers, core_layout: physical };
  }
  private parts(): Part[] {
    const n = Number(this.count.value);
    if (!this.layers.length)
      return legacy(Number.isInteger(n) && n > 0 && n <= 128 ? n : 0, this.physical);
    return this.layers.map((l) => ({
      ...structuredClone(l),
      physical: structuredClone(
        this.physical[l.slot ?? 0] ?? { mark: '', colours: [], area_mm2: '' },
      ),
    }));
  }
  private refresh() {
    const nodes = this.parts();
    this.summary.textContent = [
      ['core', 'cores'],
      ['screen', 'screens'],
      ['group', 'groups'],
    ]
      .map(
        ([k, label]) =>
          nodes.filter(
            (n) =>
              n.kind === k ||
              (k === 'core' && hasCoreSlot(n)) ||
              (k === 'group' && n.kind === 'pair'),
          ).length +
          ' ' +
          label,
      )
      .join(' · ');
    this.preview.replaceChildren(graphic(nodes, new Set(), false, () => {}));
    this.preview.inert = true;
  }
}
