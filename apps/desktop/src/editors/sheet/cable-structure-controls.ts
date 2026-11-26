/** Explicit cable construction draft; complete rows survive invalid previews without inferred edits. */
import type { CableBodyRow, CableReviewRow, CableStructureRow } from '../../bridge/types';
import { element } from '../../shared/controls/ui';
export class CableStructureControls {
  readonly root = element('details', 'settings-form');
  private body = element('div', 'settings-form');
  private row: CableReviewRow | null = null;
  private cable: CableBodyRow | null = null;
  private data: CableStructureRow = { pairs: [], shields: [], bonds: [] };
  private blocked = false;
  constructor(private edited: () => void) {
    this.root.append(element('summary', '', 'Pairs, screens and bonds'), this.body);
  }
  bind(row: CableReviewRow, cable: CableBodyRow | undefined) {
    this.row = row;
    this.cable = cable ?? null;
    this.data = structuredClone(cable?.structure ?? { pairs: [], shields: [], bonds: [] });
    this.render();
  }
  value() {
    return structuredClone(this.data);
  }
  controls(blocked: boolean) {
    this.blocked = blocked;
    for (const control of this.body.querySelectorAll<
      HTMLInputElement | HTMLSelectElement | HTMLButtonElement
    >('input,select,button'))
      control.disabled = blocked;
  }
  private change() {
    this.edited();
  }
  private optionSelect(
    label: string,
    value: string,
    options: { id: string; label: string }[],
    change: (value: string) => void,
  ) {
    const select = element('select', 'property-input');
    select.setAttribute('aria-label', label);
    for (const item of [{ id: '', label: 'Choose…' }, ...options]) {
      const option = element('option', '', item.label);
      option.value = item.id;
      select.append(option);
    }
    if (value && !options.some((o) => o.id === value)) {
      const option = element('option', '', `Unavailable reference · ${value}`);
      option.value = value;
      select.append(option);
    }
    select.value = value;
    select.addEventListener('change', () => {
      change(select.value);
      this.change();
    });
    const field = element('label', 'settings-field');
    field.append(element('span', '', label), select);
    return field;
  }
  private action(label: string, run: () => void) {
    const button = element('button', 'plain', label);
    button.addEventListener('click', () => {
      run();
      this.render();
      this.change();
    });
    return button;
  }
  private next(kind: 'pairs' | 'shields' | 'bonds') {
    return this.row?.structure_ids[kind].find(
      (id) => !this.data[kind].some((item) => item.id === id),
    );
  }
  private render() {
    this.body.replaceChildren();
    if (!this.row || !this.cable) {
      this.body.append(
        element(
          'p',
          'settings-note',
          'Create and apply a cable grouping before editing its construction.',
        ),
      );
      return;
    }
    this.body.append(
      element(
        'p',
        'settings-note',
        'Pairs group two cores without connecting them. A screen joins its A/B ports; only explicit bonds connect it to terminals. Resolve coverage and bonds before moving cores or removing screens.',
      ),
    );
    const coreOptions = this.cable.conductors.map((id) => ({
      id,
      label: this.row!.conductors.find((c) => c.id === id)?.label ?? id,
    }));
    this.data.pairs.forEach((pair, index) => {
      const box = element('fieldset');
      box.append(element('legend', '', `Pair ${index + 1} · ${pair.id}`));
      for (const n of [0, 1] as const)
        box.append(
          this.optionSelect(
            `Pair ${index + 1} core ${n + 1}`,
            pair.cores[n],
            coreOptions,
            (value) => {
              pair.cores[n] = value;
            },
          ),
        );
      box.append(
        this.action(`Remove pair ${index + 1}`, () => {
          this.data.pairs.splice(index, 1);
        }),
      );
      this.body.append(box);
    });
    const pairId = this.next('pairs');
    if (pairId)
      this.body.append(
        this.action('Add pair', () => {
          this.data.pairs.push({ id: pairId, cores: ['', ''] });
        }),
      );
    this.data.shields.forEach((screen, index) => {
      const box = element('fieldset');
      box.append(element('legend', '', `Screen ${index + 1} · ${screen.id}`));
      for (const core of coreOptions) {
        const input = element('input');
        input.type = 'checkbox';
        input.checked = screen.cores.includes(core.id);
        input.setAttribute('aria-label', `Screen ${index + 1} covers ${core.id}`);
        input.addEventListener('change', () => {
          screen.cores = input.checked
            ? [...screen.cores, core.id]
            : screen.cores.filter((id) => id !== core.id);
          this.change();
        });
        const label = element('label', 'settings-field');
        label.append(input, element('span', '', core.label));
        box.append(label);
      }
      box.append(
        this.action(`Remove screen ${index + 1}`, () => {
          this.data.shields.splice(index, 1);
        }),
      );
      this.body.append(box);
    });
    const shieldId = this.next('shields');
    if (shieldId)
      this.body.append(
        this.action('Add screen', () => {
          this.data.shields.push({ id: shieldId, cores: [] });
        }),
      );
    this.data.bonds.forEach((bond, index) => {
      const box = element('fieldset');
      box.append(element('legend', '', `Bond ${index + 1} · ${bond.id}`));
      box.append(
        this.optionSelect(
          `Bond ${index + 1} screen`,
          bond.shield,
          this.data.shields.map((s, n) => ({ id: s.id, label: `Screen ${n + 1} · ${s.id}` })),
          (value) => {
            bond.shield = value;
          },
        ),
      );
      box.append(
        this.optionSelect(
          `Bond ${index + 1} end`,
          bond.end,
          [
            { id: 'a', label: 'A' },
            { id: 'b', label: 'B' },
          ],
          (value) => {
            bond.end = value;
            this.render();
          },
        ),
      );
      const end = this.cable!.endpoints[bond.end === 'b' ? 1 : 0];
      box.append(
        this.optionSelect(
          `Bond ${index + 1} terminal`,
          bond.terminal,
          this.row!.terminals.filter((t) => t.endpoints.includes(end)),
          (value) => {
            bond.terminal = value;
          },
        ),
      );
      box.append(
        this.action(`Remove bond ${index + 1}`, () => {
          this.data.bonds.splice(index, 1);
        }),
      );
      this.body.append(box);
    });
    const bondId = this.next('bonds');
    if (bondId)
      this.body.append(
        this.action('Add screen bond', () => {
          this.data.bonds.push({
            id: bondId,
            shield: this.data.shields[0]?.id ?? '',
            end: 'a',
            terminal: '',
          });
        }),
      );
    this.controls(this.blocked);
  }
}
