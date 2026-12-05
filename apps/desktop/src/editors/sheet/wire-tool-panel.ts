import { element } from '../../shared/controls/ui';
/** Wire stages describe retained intent; the tool and Rust own targets and validity. */
import type { WireRow } from '../../bridge/types';
import { CanvasToolPanel } from '../../shared/tools/canvas-tool-panel';
export interface WirePanelState {
  active: boolean;
  row: WireRow | null;
  routing: boolean;
  source: boolean;
  destination: boolean;
  join?: boolean;
  bends: number;
  choice: string | null;
  pending: boolean;
  previewing: boolean;
  committing: boolean;
  error: string;
}
export class WireToolPanel {
  private panel: CanvasToolPanel;
  private choices: HTMLSelectElement;
  private choicesKey = '';
  private bar: HTMLElement;
  private joinNote = element('p', 'wire-join-note');
  constructor(
    bar: HTMLElement,
    fields: HTMLSelectElement[],
    private finish: HTMLButtonElement,
    actions: HTMLButtonElement[],
  ) {
    this.bar = bar;
    this.joinNote.setAttribute('role', 'status');
    this.joinNote.setAttribute('aria-live', 'polite');
    bar.dataset.canvasToolPanel = 'true';
    this.choices = fields[1];
    this.panel = new CanvasToolPanel(bar, {
      content: [...fields, this.joinNote],
      fields,
      actions,
      hint: 'Click: bend · Double-click / Enter: Finish · Backspace: Back · Escape: Cancel · Alt: no snap',
    });
  }
  private connectionChoices(matches: WireRow['matches'], choice: string | null) {
    const key = JSON.stringify(matches);
    if (key !== this.choicesKey) {
      this.choicesKey = key;
      this.choices.replaceChildren();
      const placeholder = element('option', '', 'Choose existing or create another…');
      placeholder.value = '';
      this.choices.append(placeholder);
      for (const match of matches) {
        const option = element(
          'option',
          '',
          `${match.label}${match.route ? ' · select its existing route' : ' · route existing conductor'}`,
        );
        option.value = match.id;
        this.choices.append(option);
      }
      const another = element('option', '', 'Create another conductor');
      another.value = 'new';
      this.choices.append(another);
    }
    this.choices.value = choice ?? '';
  }
  update(s: WirePanelState) {
    this.bar.classList.toggle('wire-compact', !s.routing);
    this.bar.setAttribute('role', s.routing ? 'dialog' : 'toolbar');
    this.bar.setAttribute('aria-label', s.routing ? 'Route existing conductor' : 'Wire drawing');
    this.connectionChoices(s.row?.matches ?? [], s.choice);
    this.joinNote.hidden = !s.join;
    this.joinNote.textContent = s.join
      ? `Connecting · ${(s.row?.join_notices ?? []).join(' ')}`
      : '';
    const choosing = s.routing && !s.row?.selected_conductor;
    const ambiguous = !!s.destination && !s.routing && !!s.row?.matches.length && !s.choice;
    const checking = s.pending || s.previewing;
    this.panel.update({
      active: s.active,
      hint: s.row?.cable
        ? 'Click: bend · Click connector: connect cable · Backspace: Back · Escape: Cancel'
        : 'Click: bend · Double-click / Enter: Finish · Backspace: Back · Escape: Cancel · Alt: no snap',
      stage:
        s.row?.cable && !s.error
          ? s.source
            ? 'Choose destination cable connector'
            : 'Choose source cable connector'
          : !s.row
            ? 'Preparing wire tool'
            : s.committing
              ? 'Finishing connection'
              : s.error
                ? 'Check the connection'
                : choosing
                  ? '1 · Choose conductor'
                  : !s.source
                    ? s.routing
                      ? '2 · Choose source pin'
                      : '1 · Choose start position'
                    : ambiguous
                      ? '3 · Choose connection'
                      : s.destination
                        ? 'Review connection'
                        : `${s.routing ? 3 : 2} · Choose destination`,
      instruction:
        s.row?.cable && !s.error
          ? 'Click empty space to add a bend. Click the destination connector to finish.'
          : s.error
            ? 'Choose a valid terminal or connection, or cancel.'
            : choosing
              ? 'Choose a real conductor. An existing route is selected without an edit.'
              : !s.source
                ? s.routing
                  ? 'Click either placed endpoint pin of the selected conductor.'
                  : 'Click a terminal pin, cable connector, or empty position. The target determines wire or cable.'
                : ambiguous
                  ? 'These pins are already connected. Choose an existing conductor or explicitly create another, then Finish.'
                  : s.destination
                    ? 'Review the current connection choice, then Finish. Back changes the destination.'
                    : `${s.bends} accepted bends. Click to add bends; Enter or double-click finishes floating. Click a terminal pin to connect.`,
      error: s.error,
      feedback: checking ? 'Checking the latest connection…' : (s.row?.message ?? ''),
    });
    this.finish.title =
      s.error ||
      (s.row?.cable && !s.destination
        ? 'Click a destination cable connector'
        : s.committing
          ? 'Finishing the captured connection'
          : checking
            ? 'Checking the latest connection'
            : choosing
              ? 'Choose an existing conductor first'
              : !s.source
                ? 'Choose a starting position, terminal pin or cable connector'
                : !s.destination
                  ? 'Finish at the current preview position, including a floating end'
                  : ambiguous
                    ? 'Choose an existing conductor or Create another conductor'
                    : !s.row?.valid
                      ? 'Prepare a valid connection first'
                      : 'Finish the captured connection preview');
    if (!s.join && s.row?.connector?.target.kind === 'route')
      this.finish.title =
        s.row.connector.available === false
          ? s.row.connector.label
          : 'Click the highlighted target to connect · Undo reverses the connection';
    this.finish.setAttribute('aria-description', this.finish.title);
  }
}
