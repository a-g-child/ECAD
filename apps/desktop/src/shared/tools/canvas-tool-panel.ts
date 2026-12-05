/** Shared non-modal tool presentation; retained controllers own validation and actions. */
import { element } from '../controls/ui';
let nextPanel = 0;
export interface CanvasToolPanelState {
  active: boolean;
  stage: string;
  instruction: string;
  error: string;
  feedback: string;
  hint?: string;
}
/** Retain supplied fields/buttons, with scrollable content and an always-exposed footer. */
export class CanvasToolPanel {
  private stage = element('strong', 'placement-stage');
  private instruction = element('p', 'placement-instruction');
  private error = element('p', 'placement-error');
  private feedback = element('p', 'placement-feedback');
  private hint = element('span', 'move-note');
  constructor(
    bar: HTMLElement,
    options: {
      content: HTMLElement[];
      fields?: HTMLElement[];
      actions: HTMLButtonElement[];
      hint: string;
    },
  ) {
    bar.classList.toggle('guided-tool-panel', true);
    const body = element('div', 'placement-body');
    const guidance = element('div', 'placement-guidance');
    guidance.setAttribute('role', 'status');
    guidance.setAttribute('aria-live', 'polite');
    guidance.append(this.stage, this.instruction);
    this.error.setAttribute('role', 'alert');
    const id = `placement-help-${++nextPanel}`;
    this.instruction.id = `${id}-instruction`;
    this.error.id = `${id}-error`;
    for (const field of options.fields ?? [])
      field.setAttribute('aria-describedby', `${this.instruction.id} ${this.error.id}`);
    this.error.hidden = true;
    const footer = element('div', 'placement-footer');
    this.hint.textContent = options.hint;
    footer.append(...options.actions, this.hint);
    body.append(guidance, ...options.content, this.feedback, this.error);
    bar.append(body, footer);
  }
  update(state: CanvasToolPanelState) {
    if (state.hint !== undefined) this.hint.textContent = state.hint;
    for (const [node, text] of [
      [this.stage, state.stage],
      [this.instruction, state.instruction],
      [this.error, state.error],
      [this.feedback, state.feedback],
    ] as const)
      if (node.textContent !== text) node.textContent = text;
    this.error.hidden = !state.active || !state.error;
    this.feedback.hidden = !state.feedback;
  }
}
/** Native disclosure keeps exact coordinate fields and their editing ownership intact. */
export function exactPositionFields(
  x: HTMLInputElement,
  y: HTMLInputElement,
  title = 'Exact position',
) {
  return exactCoordinateFields(title, [
    { label: 'X', input: x },
    { label: 'Y', input: y },
  ]);
}
/** Label retained exact fields, including a route segment's changing perpendicular axis. */
export function exactCoordinateFields(
  title: string,
  coordinates: { label: string | HTMLElement; input: HTMLInputElement }[],
) {
  const details = element('details', 'placement-coordinates');
  details.open = true;
  const fields = element('div', 'placement-coordinate-fields');
  for (const { label: name, input } of coordinates) {
    const label = element('label');
    label.append(typeof name === 'string' ? element('span', '', name) : name, input);
    fields.append(label);
  }
  const summary = element('summary', '', title);
  summary.addEventListener('keydown', (event) => {
    if (event.repeat && ['Enter', ' '].includes(event.key)) event.preventDefault();
  });
  details.append(summary, fields);
  return details;
}
