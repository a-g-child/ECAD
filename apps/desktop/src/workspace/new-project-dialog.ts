/** Review single-project replacement while retaining the original revision through Save/choosers. */
import type { Context, Reply, Snapshot } from '../bridge/types';
import type { Shell } from './shell';
import { chooseFile, errorText, inputId, send } from '../bridge/transport';
import { element } from '../shared/controls/ui';
export class NewProjectDialog {
  private dialog = element('dialog', 'settings-dialog');
  private pending = false;
  get active() {
    return this.dialog.open;
  }
  constructor(
    private shell: Shell,
    private apply: (reply: Reply) => Promise<void>,
  ) {
    this.dialog.setAttribute('aria-label', 'New project');
    shell.app.append(this.dialog);
    this.dialog.addEventListener('cancel', (event) => {
      event.preventDefault();
      if (!this.pending) this.close();
    });
  }
  open(context: Context, snapshot: Snapshot) {
    const captured = structuredClone({
      ...context,
      selection: [],
      view: null,
      sheet: null,
      focus: 'workspace',
    });
    const title = element('h2', '', 'New project');
    const note = element(
      'p',
      'settings-note',
      snapshot.dirty
        ? 'The current project has unsaved changes. Save it or explicitly discard those changes before creating a new project.'
        : 'Create an empty project with one template-backed schematic sheet. Choose a file when you first save.',
    );
    const error = element('p', 'settings-error');
    error.setAttribute('role', 'alert');
    const actions = element('div', 'settings-actions');
    const add = (label: string, operation: () => Promise<void>) => {
      const button = element('button', 'plain', label);
      button.type = 'button';
      button.addEventListener('click', () => {
        if (this.pending) return;
        this.pending = true;
        for (const b of actions.querySelectorAll('button')) b.disabled = true;
        error.textContent = '';
        void operation()
          .catch((e) => {
            error.textContent = errorText(e);
          })
          .finally(() => {
            this.pending = false;
            for (const b of actions.querySelectorAll('button')) b.disabled = false;
          });
      });
      actions.append(button);
    };
    const create = async (discard: boolean) => {
      const reply = await send({
        type: 'new_project',
        context: captured,
        discard,
        input: inputId(),
      });
      await this.apply(reply);
      this.close();
    };
    if (snapshot.dirty) {
      add('Save and create', async () => {
        let reply: Reply | null = await send({
          type: 'action',
          action: 'document.save',
          context: captured,
          input: inputId(),
        });
        if (reply.request === 'save_as') reply = await chooseFile(true);
        if (!reply) {
          error.textContent = 'Save cancelled. The current project remains open.';
          return;
        }
        await this.apply(reply);
        await create(false);
      });
      add('Discard and create', () => create(true));
    } else add('Create project', () => create(false));
    const cancel = element('button', 'plain', 'Cancel');
    cancel.addEventListener('click', () => {
      if (!this.pending) this.close();
    });
    actions.append(cancel);
    const form = element('div', 'settings-form');
    form.append(title, note, error, actions);
    this.dialog.replaceChildren(form);
    this.dialog.showModal();
    cancel.focus();
  }
  private close() {
    this.dialog.close();
    this.shell.canvas.focus();
  }
}
