import { controlHelp } from '../controls/control-help';
/** One multiline editor for cell/free text; inline placeholders map to typed stored runs. */
import type { TemplateRun, SheetField } from '../../bridge/types';
import { element } from '../controls/ui';
import { textEditor } from '../../text';
import { formatTemplateText, parseTemplateText } from './template-text-codec';
import { TemplateVariablePicker } from './template-variable-picker';
export class TextContentEditor {
  readonly runFields = element('div', 'template-run-fields text-content');
  readonly textarea: HTMLTextAreaElement;
  constructor(
    readonly runs: TemplateRun[],
    changed: () => void,
    options: {
      literal?: boolean;
      label?: string;
      className?: string;
      rows?: number;
      fields?: SheetField[];
    } = {},
  ) {
    this.runFields.dataset.variableEditor = '';
    const text = textEditor(
      options.className ?? 'property-input property-text template-text-input',
      options.rows ?? 5,
    );
    this.textarea = text;
    text.setAttribute('aria-label', options.label ?? 'Text and variables');
    if (options.literal) {
      text.value = runs.map((run) => run.value).join('');
      controlHelp(
        text,
        'Multiline literal text. Enter inserts a line break; Ctrl/Cmd+Enter applies.',
      );
      text.addEventListener('input', () => {
        runs.splice(0, runs.length, { kind: 'literal', value: text.value });
        changed();
      });
      this.runFields.append(text);
      return;
    }
    controlHelp(
      text,
      'Multiline text with {{field}} variables. Right-click or use Insert variable.',
    );
    text.value = options.literal ? runs.map((run) => run.value).join('') : formatTemplateText(runs);
    const initialText = text.value;
    const initialRuns = structuredClone(runs);
    const insert = element('button', 'plain', 'Insert variable');
    insert.type = 'button';
    const label = element('label', 'template-text-label');
    label.append(element('span', '', options.label ?? 'Text and variables'), text);
    const toolbar = element('div', 'template-text-toolbar');
    toolbar.append(insert);
    const error = element('div', 'variable-error');
    error.setAttribute('role', 'alert');
    const picker = new TemplateVariablePicker(options.fields);
    let composing = false;
    text.addEventListener('compositionstart', () => {
      composing = true;
    });
    text.addEventListener('compositionend', () => {
      composing = false;
    });
    text.addEventListener('input', () => {
      // An unchanged editor must not normalize legacy run boundaries or empty literal runs.
      const next =
        text.value === initialText
          ? structuredClone(initialRuns)
          : options.literal
            ? [{ kind: 'literal' as const, value: text.value }]
            : parseTemplateText(text.value);
      runs.splice(0, runs.length, ...next);
      error.textContent = '';
      changed();
    });
    const open = () => {
      if (text.disabled || composing) return;
      const [start, end, scroll] = [text.selectionStart, text.selectionEnd, text.scrollTop];
      picker.open((key) => {
        if (!text.isConnected || text.disabled) return;
        text.focus({ preventScroll: true });
        text.setSelectionRange(start, end);
        text.scrollTop = scroll;
        if (key === null) return;
        // Native insertion retains the textarea's undo/redo stack, selection and IME behavior.
        // Keep this legacy editing API isolated until webviews offer an equivalent undoable edit.
        if (!document.execCommand('insertText', false, `{{${key}}}`))
          error.textContent = `Could not insert automatically. Type {{${key}}} at the cursor.`;
      });
    };
    insert.addEventListener('click', open);
    if (!options.literal)
      text.addEventListener('contextmenu', (e) => {
        e.preventDefault();
        e.stopPropagation();
        open();
      });
    controlHelp(text, 'Variables use {{field}}. Use \\{{ for literal braces.');
    controlHelp(insert, 'Choose a variable to insert at the caret or replace selected text.');
    this.runFields.append(label);
    if (!options.literal) this.runFields.append(toolbar, error, picker.dialog);
  }
}
