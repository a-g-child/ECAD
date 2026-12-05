import { CreationDefaults } from './creation-defaults';
import { lineStyle } from './shared/controls/line-style';
import { dialogFrame } from './shared/controls/dialog-frame';
import { controlHelp } from './shared/controls/control-help';
/** Project fallbacks are reviewed locally; Apply submits one guarded settings command. */
import { unitPicker } from './shared/controls/unit-picker';
import { dimension, readDimension, writeDimension } from './shared/controls/dimensions';
import type { Context, DrawingDefaults, Reply } from './bridge/types';
import type { Shell } from './workspace/shell';
import { element } from './shared/controls/ui';
import { appearanceControl } from './shared/controls/appearance-controls';
import { applyTextKey } from './text';
import { FontPalette } from './shared/controls/font-palette';
import type { FontProperties } from './shared/text/font-properties';
import { send, inputId, errorText } from './bridge/transport';
export class DefaultsDialog {
  private dialog = element('dialog', 'settings-dialog');
  private form = element('form', 'settings-form');
  private error = element('div', 'settings-error');
  private applyButton = element('button', 'plain', 'Apply defaults');
  private cancel = element('button', 'plain', 'Cancel');
  private fields = new Map<keyof DrawingDefaults, HTMLInputElement | HTMLTextAreaElement>();
  private shared = element('section', 'settings-form');
  private creation = new CreationDefaults(this.shared);
  private fontHost = element('div');
  private pattern = lineStyle('solid', () => {});
  private fontValues: FontProperties = {};
  private heading = element('h2');
  private baseline: DrawingDefaults | null = null;
  private captured: Context | null = null;
  private pending = false;
  get active() {
    return this.dialog.open;
  }
  constructor(
    private shell: Shell,
    private apply: (reply: Reply) => Promise<void>,
    private status: (message: string, error?: boolean) => void,
  ) {
    const heading = this.heading;
    heading.id = 'drawing-defaults-heading';
    this.dialog.setAttribute('aria-labelledby', heading.id);
    this.form.append(heading);
    this.form.append(
      this.creation.category,
      this.shared,
      this.creation.captions,
      this.creation.wires,
    );
    this.shared.append(this.fontHost);
    const definitions: [keyof DrawingDefaults, string][] = [
      ['stroke_width', 'Default stroke width (µm)'],
      ['colour', 'Default output colour'],
    ];
    for (const [key, caption] of definitions) {
      const label = element('label', 'settings-field');
      const field = element('input', 'property-input');
      field.setAttribute('aria-label', caption);
      if (key === 'text_height' || key === 'stroke_width') field.inputMode = 'numeric';
      controlHelp(
        field,
        'Lengths use the selected units (0.001 mm internal precision); colour uses #rrggbb. Font availability depends on the system. These values apply wherever a drawing property inherits the project fallback.',
      );
      this.fields.set(key, field);
      label.append(
        element('span', '', caption),
        key === 'colour' ? appearanceControl(field, key) : field,
      );
      this.shared.append(label);
      if (key === 'text_height' || key === 'stroke_width')
        dimension(field, caption, label.firstElementChild as HTMLElement);
    }
    const patternLabel = element('label', 'settings-field');
    this.pattern.setAttribute('aria-label', 'Default line style');
    patternLabel.append(element('span', '', 'Default line style'), this.pattern);
    this.shared.append(patternLabel);
    this.form.append(unitPicker());
    this.error.setAttribute('role', 'alert');
    this.error.setAttribute('aria-live', 'polite');
    const actions = element('div', 'settings-actions');
    this.applyButton.type = 'submit';
    this.cancel.type = 'button';
    actions.append(this.cancel, this.applyButton);
    this.form.append(this.error, actions);
    this.dialog.append(this.form);
    dialogFrame(this.dialog, 'appearance', this.applyButton, this.cancel, this.form);
    shell.app.append(this.dialog);
    this.form.addEventListener('submit', (e) => {
      e.preventDefault();
      void this.commit();
    });
    this.form.addEventListener('keydown', (e) => {
      if (applyTextKey(e)) {
        e.preventDefault();
        void this.commit();
      }
    });
    this.cancel.addEventListener('click', () => this.close());
    this.dialog.addEventListener('cancel', (e) => {
      e.preventDefault();
      if (!this.pending) this.close();
    });
  }
  open(context: Context | null, values: DrawingDefaults) {
    this.baseline = values;
    this.heading.textContent = context ? 'Drawing defaults' : 'Defaults for new projects';
    this.heading.title = '';
    this.heading.removeAttribute('aria-description');
    controlHelp(
      this.heading,
      context
        ? 'Save the project to keep these drawing settings.'
        : 'Saved on this computer and copied into each new project.',
    );
    this.creation.category.options[0].text = context
      ? 'Project drawing appearance'
      : 'Drawing appearance';
    this.captured = context;
    this.creation.load(values);
    this.error.textContent = '';
    this.pattern.value = values.line_pattern ?? 'solid';
    for (const [key, field] of this.fields) {
      writeDimension(field, String(values[key] ?? ''));
      field.dispatchEvent(new Event('input'));
    }
    this.fontValues = {
      font: values.font,
      height: values.text_height,
      bold: values.text_format?.bold ?? null,
      italic: values.text_format?.italic ?? null,
      horizontal: values.text_format?.horizontal ?? null,
      vertical: values.text_format?.vertical ?? null,
    };
    const palette = new FontPalette(
      [this.fontValues],
      'Default',
      () => {},
      () => {},
      {
        defaults: [],
        labels: { font: 'Default font family', height: 'Default text height (µm)' },
      },
    );
    palette.root.addEventListener('keydown', (e) => {
      if (
        e.key === 'Enter' &&
        !e.ctrlKey &&
        !e.metaKey &&
        !(e.target instanceof HTMLTextAreaElement)
      )
        e.preventDefault();
    });
    this.fontHost.replaceChildren(palette.root);
    this.dialog.showModal();
    palette.root.querySelector('textarea')!.focus();
  }
  private close() {
    this.dialog.close();
    this.baseline = null;
    if (this.captured) this.shell.canvas.focus();
    this.captured = null;
  }
  private async commit() {
    if (this.pending || !this.baseline) return;
    this.pending = true;
    this.error.textContent = '';
    for (const field of this.form.querySelectorAll<HTMLInputElement>('input,textarea,select'))
      field.disabled = true;
    this.applyButton.disabled = this.cancel.disabled = true;
    try {
      const defaults = Object.fromEntries(
        [...this.fields].map(([key, field]) => [key, readDimension(field)]),
      );
      defaults.font = this.fontValues.font ?? '';
      defaults.text_height = this.fontValues.height ?? '';
      const text_format = {
        bold: this.fontValues.bold,
        italic: this.fontValues.italic,
        horizontal: this.fontValues.horizontal,
        vertical: this.fontValues.vertical,
      };
      const values = {
        ...defaults,
        ...this.creation.values(),
        text_format,
        line_pattern: this.pattern.value,
      };
      if (this.captured) {
        const reply = await send({
          type: 'update_defaults',
          context: this.captured,
          defaults: values,
          input: inputId(),
        });
        this.close();
        await this.apply(reply);
        this.status(reply.message ?? 'Drawing defaults updated');
      } else {
        await send({
          type: 'save_user_defaults',
          defaults: values,
          expected: this.baseline,
          input: inputId(),
        });
        this.close();
        this.status('Defaults saved for new projects');
      }
    } catch (error) {
      this.error.textContent = errorText(error);
    } finally {
      this.pending = false;
      for (const field of this.form.querySelectorAll<HTMLInputElement>('input,textarea,select'))
        field.disabled = false;
      this.applyButton.disabled = this.cancel.disabled = false;
    }
  }
}
