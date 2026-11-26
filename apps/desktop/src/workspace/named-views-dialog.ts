/** Local named views are captured to one editor; fields/IME and stale callbacks never navigate implicitly. */
import type { Snapshot } from '../bridge/types';
import { closeButton, element } from '../shared/controls/ui';
import { dialogFrame } from '../shared/controls/dialog-frame';
import { CameraViewsStore } from './camera-views-store';
import type { EditorCameras, CameraFrame } from './editor-cameras';
export class NamedViewsDialog {
  private dialog = element('dialog', 'settings-dialog');
  private title = element('h2', '', 'Named views');
  private note = element('p', 'settings-note');
  private error = element('p', 'settings-error');
  private select = element('select', 'property-input');
  private name = element('input', 'property-input');
  private save = element('button', 'plain', 'Save current camera');
  private restore = element('button', 'plain', 'Restore view');
  private rename = element('button', 'plain', 'Rename view');
  private remove = element('button', 'plain', 'Delete view');
  private close = closeButton();
  private reset = element('button', 'plain', 'Reset unsupported named views');
  private captured: CameraFrame | null = null;
  private composing = false;
  get active() {
    return this.dialog.open;
  }
  constructor(
    private owner: {
      snapshot: () => Snapshot | null;
      cameras: EditorCameras;
      blocked: () => boolean;
      changed: () => void;
      status: (message: string, error?: boolean) => void;
    },
    private store = new CameraViewsStore({
      getItem: (key) => localStorage.getItem(key),
      setItem: (key, value) => localStorage.setItem(key, value),
    }),
  ) {
    this.dialog.setAttribute('aria-label', 'Named views');
    this.name.setAttribute('aria-label', 'View name');
    this.name.maxLength = 80;
    this.select.setAttribute('aria-label', 'Saved views');
    this.error.setAttribute('role', 'alert');
    this.reset.hidden = true;
    const actions = element('div', 'settings-actions');
    actions.append(this.save, this.rename, this.remove, this.restore, this.close);
    this.dialog.append(
      this.title,
      this.note,
      this.select,
      this.name,
      this.reset,
      this.error,
      actions,
    );
    dialogFrame(this.dialog, 'fit', this.restore, this.close);
    document.body.append(this.dialog);
    this.name.addEventListener('input', () => this.sync());
    this.select.addEventListener('change', () => {
      this.name.value = this.select.value;
      this.sync();
    });
    this.close.addEventListener('click', () => this.dialog.close());
    this.dialog.addEventListener('close', () => {
      this.captured = null;
      this.owner.changed();
    });
    this.dialog.addEventListener('compositionstart', () => {
      this.composing = true;
      this.sync();
    });
    this.dialog.addEventListener('compositionend', () => {
      this.composing = false;
      this.sync();
    });
    this.dialog.addEventListener('keydown', (e) => {
      if (
        (e.repeat || e.isComposing) &&
        ['Enter', ' '].includes(e.key) &&
        e.target instanceof HTMLButtonElement
      )
        e.preventDefault();
    });
    this.save.addEventListener('click', () => this.change('save'));
    this.rename.addEventListener('click', () => this.change('rename'));
    this.remove.addEventListener('click', () => this.change('delete'));
    this.restore.addEventListener('click', () => {
      const frame = this.current();
      if (!frame) return;
      const row = this.store
        .read()
        .entries.find((r) => r.scope === frame.scope && r.name === this.select.value);
      if (!row || row.compatibility !== frame.compatibility) return;
      this.owner.cameras.restore(this.owner.snapshot()!, row.box);
      this.dialog.close();
      this.owner.status(`View restored · ${row.name}`);
    });
    this.reset.addEventListener('click', () => {
      if (!this.current()) return;
      this.error.textContent = this.store.reset();
      this.render();
    });
    window.addEventListener('storage', () => {
      if (this.active) this.render();
    });
  }
  open() {
    const snapshot = this.owner.snapshot();
    const frame = snapshot && this.owner.cameras.capture(snapshot);
    if (!frame) return;
    this.captured = frame;
    this.composing = false;
    this.name.value = '';
    this.error.textContent = '';
    this.render();
    this.dialog.showModal();
    this.name.focus();
    this.owner.changed();
  }
  private current() {
    const snapshot = this.owner.snapshot(),
      frame = snapshot && this.owner.cameras.capture(snapshot);
    return this.active &&
      !this.composing &&
      !this.owner.blocked() &&
      frame?.stamp === this.captured?.stamp
      ? frame
      : null;
  }
  private render() {
    const old = this.select.value,
      state = this.store.read();
    this.select.replaceChildren();
    for (const row of state.entries.filter((r) => r.scope === this.captured?.scope)) {
      const option = element(
        'option',
        '',
        `${row.name}${row.compatibility !== this.captured?.compatibility ? ' · layout changed' : ''}`,
      );
      option.value = row.name;
      this.select.append(option);
    }
    if ([...this.select.options].some((o) => o.value === old)) this.select.value = old;
    this.reset.hidden = !state.issue;
    this.error.textContent = state.issue;
    this.note.textContent = `${this.captured?.label ?? ''} · personal camera preferences on this device. Save as uses a separate file scope.`;
    this.sync();
  }
  sync() {
    if (!this.captured) return;
    const current = this.current(),
      state = this.store.read(),
      name = this.name.value.trim().normalize('NFC');
    const row = state.entries.find(
      (r) => r.scope === this.captured?.scope && r.name === this.select.value,
    );
    const blocked = !current || !!state.issue;
    this.save.disabled = blocked || !name;
    this.rename.disabled = blocked || !name || !row;
    this.remove.disabled = blocked || !row;
    this.restore.disabled = blocked || !row || row.compatibility !== current?.compatibility;
    this.reset.disabled = !current;
    if (this.active && !current && !this.composing && !this.owner.blocked())
      this.error.textContent = 'The editor or document changed. Close and reopen Named views.';
  }
  private change(kind: 'save' | 'rename' | 'delete') {
    const frame = this.current();
    if (!frame) return;
    const name = this.name.value.trim().normalize('NFC'),
      selected = this.select.value;
    if (kind !== 'delete' && (!name || name.length > 80)) return;
    const issue = this.store.update((entries) => {
      if (kind !== 'save' && !entries.some((r) => r.scope === frame.scope && r.name === selected))
        throw new Error('This view changed in another window.');
      if (
        kind === 'rename' &&
        selected !== name &&
        entries.some((r) => r.scope === frame.scope && r.name === name)
      )
        throw new Error('Choose a different view name.');
      const next = entries.filter(
        (r) => r.scope !== frame.scope || r.name !== (kind === 'save' ? name : selected),
      );
      if (kind === 'save')
        next.push({
          scope: frame.scope,
          name,
          compatibility: frame.compatibility,
          box: [...frame.box],
        });
      if (kind === 'rename')
        next.push({
          ...entries.find((r) => r.scope === frame.scope && r.name === selected)!,
          name,
        });
      return next;
    });
    if (issue) {
      this.error.textContent = issue;
      return;
    }
    this.render();
    if (kind !== 'delete') this.select.value = name;
    this.sync();
    this.owner.status(
      kind === 'delete'
        ? 'Named view deleted'
        : kind === 'rename'
          ? 'Named view renamed'
          : 'Camera view saved',
    );
  }
}
