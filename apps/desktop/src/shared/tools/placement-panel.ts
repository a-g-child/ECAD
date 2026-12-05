/** Presentation for text/symbol placement. The retained tool owns every preview and commit. */
import { CanvasToolPanel, exactPositionFields } from './canvas-tool-panel';
import { element } from '../controls/ui';
export interface PlacementPanelState {
  active: boolean;
  ready: boolean;
  content: boolean;
  valid: boolean;
  previewing: boolean;
  committing: boolean;
  error: string;
  snap: string | null;
}
/** Stable guidance strings avoid announcing each pointer coordinate through a live region. */
export function placementGuidance(state: PlacementPanelState, symbol: boolean): [string, string] {
  if (!state.ready) return ['Preparing placement', 'Wait for the placement controls.'];
  if (state.committing && !state.previewing && state.valid)
    return ['Placing', 'Finishing this placement…'];
  if (state.error) return ['Check the fields', 'Correct the highlighted input or cancel.'];
  if (!state.content)
    return [
      symbol ? '1 · Device designation' : '1 · Enter text',
      symbol ? 'Enter a designation for the device.' : 'Enter the text to place on the drawing.',
    ];
  if (state.committing)
    return ['2 · Checking position', 'Checking the latest placement before placing…'];
  if (!state.valid && !state.previewing)
    return [
      '2 · Choose position',
      'Move over the sheet or edit an exact position to prepare the preview.',
    ];
  return [
    '2 · Position and place',
    'Click the sheet to place, or set an exact position and Apply.',
  ];
}
export class PlacementPanel {
  private panel?: CanvasToolPanel;
  private error?: HTMLElement;
  constructor(
    bar: HTMLElement,
    text: HTMLElement,
    x: HTMLInputElement,
    y: HTMLInputElement,
    apply: HTMLButtonElement,
    cancel: HTMLButtonElement,
    private symbol: boolean,
    another?: HTMLButtonElement,
  ) {
    if (symbol) {
      for (const [caption, field] of [
        ['ID', text],
        ['X', x],
        ['Y', y],
      ] as const) {
        const label = element('label');
        label.append(element('span', '', caption), field);
        bar.append(label);
      }
      this.error = element('span', 'placement-error');
      this.error.setAttribute('role', 'alert');
      bar.append(apply, cancel, this.error);
      return;
    }
    this.panel = new CanvasToolPanel(bar, {
      content: [text, exactPositionFields(x, y)],
      fields: [text, x, y],
      actions: another ? [apply, another, cancel] : [apply, cancel],
      hint: 'Enter: newline · Ctrl/Cmd+Enter: Apply · Escape: Cancel',
    });
  }
  update(state: PlacementPanelState) {
    if (this.error) {
      if (this.error.textContent !== state.error) this.error.textContent = state.error;
      this.error.hidden = !state.error;
      return;
    }
    const [stage, instruction] = placementGuidance(state, this.symbol);
    this.panel?.update({
      active: state.active,
      stage,
      instruction,
      error: state.error,
      feedback: state.previewing
        ? 'Checking the latest preview…'
        : state.valid
          ? (state.snap ?? 'Position preview · no snap')
          : '',
    });
  }
}
