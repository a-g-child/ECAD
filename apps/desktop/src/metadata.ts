import { dialogFrame } from './shared/controls/dialog-frame';
import { SavedTemplateChooser } from './shared/controls/saved-template-chooser';
import { controlHelp } from './shared/controls/control-help';
/** Portable project information; profile import and sheet placement are separate future workflows. */
import type { Context, MetadataRow, Reply, TemplateCatalog } from './bridge/types';
import type { Shell } from './workspace/shell';
import { element } from './shared/controls/ui';
import { textEditor, applyTextKey } from './text';
import { send, inputId, errorText } from './bridge/transport';
export class MetadataDialog {
  private dialog = element('dialog', 'settings-dialog metadata-dialog');
  private form = element('form', 'settings-form');
  private body = element('div', 'metadata-fields');
  private error = element('div', 'settings-error');
  private applyButton = element('button', 'plain', 'Apply properties');
  private cancel = element('button', 'plain', 'Cancel');
  private fields = new Map<string, HTMLTextAreaElement>();
  private templates = new Map<string, HTMLSelectElement>();
  private captured: Context | null = null;
  private catalogToken: string | null = null;
  private pending = false;
  get active() {
    return this.dialog.open;
  }
  constructor(
    private shell: Shell,
    private apply: (reply: Reply) => Promise<void>,
    private status: (message: string) => void,
  ) {
    const title = element('h2', '', 'Project properties');
    title.id = 'project-information-heading';
    this.dialog.setAttribute('aria-labelledby', title.id);
    this.error.setAttribute('role', 'alert');
    this.error.setAttribute('aria-live', 'polite');
    const actions = element('div', 'settings-actions');
    this.applyButton.type = 'submit';
    this.cancel.type = 'button';
    actions.append(this.cancel, this.applyButton);
    controlHelp(
      title,
      'These values travel with this project. Engineer/contact is separate from drawn, checked or approved responsibilities. Reusable defaults are available under File → Profiles; drawing template defaults apply to new sheets. Existing sheets retain their chosen template.',
    );
    this.form.append(title, this.body, this.error, actions);
    this.dialog.append(this.form);
    dialogFrame(this.dialog, 'properties', this.applyButton, this.cancel, this.form);
    shell.app.append(this.dialog);
    this.form.addEventListener('submit', (event) => {
      event.preventDefault();
      void this.commit();
    });
    this.form.addEventListener('keydown', (event) => {
      if (applyTextKey(event)) {
        event.preventDefault();
        void this.commit();
      }
    });
    this.cancel.addEventListener('click', () => this.close());
    this.dialog.addEventListener('cancel', (event) => {
      event.preventDefault();
      if (!this.pending) this.close();
    });
  }
  open(context: Context, rows: MetadataRow[], catalog: TemplateCatalog) {
    this.captured = context;
    this.catalogToken = catalog.token;
    this.error.textContent = '';
    this.fields.clear();
    this.body.replaceChildren();
    for (const [group, project] of [
      ['Company / contact', false],
      ['Project', true],
    ] as const) {
      this.body.append(element('strong', 'metadata-group', group));
      for (const row of rows.filter((row) => row.key.startsWith('project.') === project)) {
        const label = element('label', 'settings-field');
        const field = textEditor('property-input property-text', 2);
        field.setAttribute('aria-label', row.label);
        field.value = row.value;
        const caption = element('span', '', row.label);
        caption.append(element('small', 'metadata-key', row.key));
        label.append(caption, field);
        this.body.append(label);
        this.fields.set(row.key, field);
      }
    }
    this.templates.clear();
    this.body.append(element('strong', 'metadata-group', 'Default drawing templates'));
    if (catalog.library_error)
      this.body.append(element('p', 'settings-note', catalog.library_error));
    for (const [key, label] of [
      ['schematic', 'Schematic template'],
      ['cover', 'Cover template'],
      ['drawing_list', 'Drawing list template'],
    ] as const) {
      const field = element('select', 'property-input');
      field.setAttribute('aria-label', label);
      const chooser = new SavedTemplateChooser(field);
      chooser.update(catalog.saved, catalog.defaults[key]);
      this.templates.set(key, field);
      const row = element('label', 'settings-field');
      row.append(element('span', '', label), chooser.element);
      this.body.append(row);
    }
    this.dialog.showModal();
    this.fields.values().next().value?.focus();
  }
  private close() {
    this.dialog.close();
    this.captured = null;
    this.shell.canvas.focus();
  }
  private async commit() {
    if (this.pending || !this.captured) return;
    this.pending = true;
    this.error.textContent = '';
    for (const field of [...this.fields.values(), ...this.templates.values()])
      field.disabled = true;
    this.applyButton.disabled = this.cancel.disabled = true;
    try {
      const reply = await send({
        type: 'update_metadata',
        template_catalog: this.catalogToken,
        template_defaults: Object.fromEntries(
          [...this.templates].map(([key, field]) => [key, field.value]),
        ),
        context: this.captured,
        values: Object.fromEntries([...this.fields].map(([key, field]) => [key, field.value])),
        input: inputId(),
      });
      this.close();
      await this.apply(reply);
      this.status(reply.message ?? 'Project information updated');
    } catch (error) {
      this.error.textContent = errorText(error);
    } finally {
      this.pending = false;
      for (const field of [...this.fields.values(), ...this.templates.values()])
        field.disabled = false;
      this.applyButton.disabled = this.cancel.disabled = false;
    }
  }
}
