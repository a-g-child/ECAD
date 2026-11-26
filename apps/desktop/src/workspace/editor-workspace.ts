import type { SearchCapture } from './design-search';
import type { SymbolEditor } from '../editors/symbol/symbol-editor';
/** Bind shared tab actions to live sheet/template sessions; editor controllers retain their state. */
import { EditorTabs, type EditorTab } from './editor-tabs';
import type { Shell } from './shell';
import type { SheetWorkspace } from '../editors/sheet/sheet-workspace';
import type { TemplateEditor } from '../editors/template/template-editor';
import type { Context, EditorTarget, Reply, Snapshot } from '../bridge/types';
import { inputId, send } from '../bridge/transport';
import { element } from '../shared/controls/ui';
function keyOf(target: EditorTarget) {
  return target.kind === 'sheet'
    ? `sheet:${target.project}:${target.sheet}`
    : target.kind === 'symbol'
      ? `symbol:${target.session}`
      : target.kind === 'template'
        ? `template:${target.session}`
        : '';
}
export class EditorWorkspace {
  private tabs: EditorTabs;
  private snapshot: Snapshot | null = null;
  private opened = new Map<string, EditorTarget>();
  private closed = new Set<string>();
  private active = '';
  constructor(
    private shell: Shell,
    private sheets: SheetWorkspace,
    private template: TemplateEditor,
    private symbol: SymbolEditor,
    private context: () => Context,
    private apply: (reply: Reply) => Promise<void>,
    private run: (operation: () => Promise<void>) => Promise<void>,
    private canNavigate: () => boolean,
    private prepareInspector: () => Promise<boolean>,
  ) {
    this.tabs = new EditorTabs(shell.editorTabs, (id, key, before) => {
      if (!canNavigate()) return;
      void run(() => this.perform(id, key, before));
    });
  }
  update(snapshot: Snapshot) {
    if (this.snapshot?.project_handle !== snapshot.project_handle) this.closed.clear();
    this.snapshot = snapshot;
    for (const [key, target] of this.opened) {
      if (
        target.kind === 'sheet' &&
        (target.project !== snapshot.project_handle ||
          !snapshot.sheets.some((s) => s.id === target.sheet))
      )
        this.opened.delete(key);
      if (
        target.kind === 'symbol' &&
        !snapshot.symbol_tabs.some((s) => s.session === target.session)
      )
        this.opened.delete(key);
      if (target.kind === 'template' && target.session !== snapshot.template_tab?.session)
        this.opened.delete(key);
    }
    const currentKey = `sheet:${snapshot.project_handle}:${this.sheets.id}`;
    if (!snapshot.template_editor && this.closed.has(currentKey)) {
      // Model reconciliation must not display a view the user deliberately closed.
      const fallback = [...this.opened.values()].find((target) => target.kind === 'sheet');
      this.sheets.show(fallback?.kind === 'sheet' ? fallback.sheet : '');
    }
    if (this.sheets.id) {
      const target: EditorTarget = {
        kind: 'sheet',
        project: snapshot.project_handle,
        sheet: this.sheets.id,
      };
      if (!this.closed.has(keyOf(target))) this.opened.set(keyOf(target), target);
    }
    if (snapshot.template_tab) {
      const target: EditorTarget = { kind: 'template', session: snapshot.template_tab.session };
      this.opened.set(keyOf(target), target);
    }
    for (const tab of snapshot.symbol_tabs) {
      const target: EditorTarget = { kind: 'symbol', session: tab.session };
      this.opened.set(keyOf(target), target);
    }
    this.active = snapshot.symbol_editor
      ? `symbol:${snapshot.symbol_tab!.session}`
      : snapshot.template_editor
        ? `template:${snapshot.template_tab!.session}`
        : this.sheets.id
          ? `sheet:${snapshot.project_handle}:${this.sheets.id}`
          : '';
    const rows: EditorTab[] = [];
    for (const [key, target] of this.opened) {
      if (target.kind === 'sheet') {
        const sheet = snapshot.sheets.find((sheet) => sheet.id === target.sheet)!;
        const owner = snapshot.drawing_documents.find((doc) => doc.sheets.includes(sheet.id));
        rows.push({
          key,
          kind: target.kind,
          label: `${sheet.number} · ${sheet.title}`,
          panel: 'sheet-editor-panel',
          dirty: snapshot.dirty,
          description: `${snapshot.name} / ${owner?.title ?? ''} / ${sheet.number} · ${sheet.title}${snapshot.dirty ? '\nProject has unsaved changes; sheet tabs share project history.' : ''}`,
        });
      } else if (target.kind === 'symbol') {
        const tab = snapshot.symbol_tabs.find((t) => t.session === target.session)!;
        rows.push({
          key,
          kind: target.kind,
          label: `Symbol: ${tab.title}`,
          panel: 'symbol-editor-panel',
          dirty: tab.dirty,
          description: `Independent definition draft · Save to ${tab.save_to}; placements stay pinned`,
        });
      } else if (target.kind === 'template' && snapshot.template_tab) {
        rows.push({
          key,
          kind: target.kind,
          label: `Template: ${snapshot.template_tab.title}`,
          panel: 'template-editor-panel',
          dirty: snapshot.template_tab.dirty || (this.template.active && this.template.pending),
          description: 'Independent template draft · Save publishes a library revision',
        });
      }
    }
    this.tabs.update(rows, this.active);
  }
  setLocked(locked: boolean) {
    if (this.snapshot) this.update(this.snapshot);
    this.tabs.setLocked(locked);
  }
  /** A trusted core navigation destination deliberately reopens its exact sheet. */
  revealSheet(id: string) {
    if (!this.snapshot?.sheets.some((s) => s.id === id)) return false;
    this.closed.delete(keyOf({ kind: 'sheet', project: this.snapshot.project_handle, sheet: id }));
    return this.sheets.show(id);
  }
  /** Optional search capture prevents a later editor/project revision from rebasing the destination. */
  async openSheet(id: string, captured?: SearchCapture) {
    if (
      !this.snapshot ||
      (captured &&
        (captured.project !== this.snapshot.project_handle ||
          JSON.stringify(captured.context.revision) !== JSON.stringify(this.snapshot.revision))) ||
      !this.canNavigate() ||
      !this.snapshot.sheets.some((sheet) => sheet.id === id)
    )
      return false;
    let activated = false;
    await this.run(async () => {
      activated = await this.activate(
        {
          kind: 'sheet',
          project: this.snapshot!.project_handle,
          sheet: id,
        },
        captured?.context,
      );
    });
    return activated;
  }
  /** Handle registered menu/palette/key requests inside the caller's serialized operation. */
  async request(request: string) {
    await this.effect(request, this.active);
  }
  private async perform(id: string, key = this.active, before?: string) {
    if (id === 'workspace.editor.activate' && key) {
      const target = this.opened.get(key);
      if (target) await this.activate(target);
      return;
    }
    if (
      !(await this.prepareInspector()) ||
      !(await this.template.prepareSwitch()) ||
      !(await this.symbol.prepareSwitch())
    )
      return;
    const reply = await send({
      type: 'action',
      context: this.context(),
      action: id,
      input: inputId(),
    });
    await this.apply({ ...reply, request: null });
    if (reply.request) await this.effect(reply.request, key, before);
  }
  private async activate(target: EditorTarget, captured?: Context) {
    if (
      !(await this.prepareInspector()) ||
      !(await this.template.prepareSwitch()) ||
      !(await this.symbol.prepareSwitch())
    )
      return false;
    const reply = await send({
      type: 'activate_editor',
      context: captured ?? this.context(),
      target,
      input: inputId(),
    });
    const key = keyOf(target);
    this.closed.delete(key);
    if (key) this.opened.set(key, target);
    await this.apply(reply);
    if (target.kind === 'empty') this.sheets.show('');
    if (this.snapshot) this.update(this.snapshot);
    this.tabs.focusActive();
    return true;
  }
  private async effect(request: string, key: string, before?: string) {
    if (request === 'editor_activate') {
      this.tabs.focusList();
      return;
    }
    if (request === 'editor_reorder') {
      if (before) this.tabs.reorder(key, before);
      else this.tabs.focusList();
      return;
    }
    if (request === 'editor_move_left' || request === 'editor_move_right') {
      this.tabs.move(key, request === 'editor_move_left' ? -1 : 1);
      this.tabs.focusActive();
      return;
    }
    const keys = this.tabs.keys;
    if (request === 'editor_next' || request === 'editor_previous') {
      const next =
        keys[
          (keys.indexOf(this.active) + (request === 'editor_next' ? 1 : -1) + keys.length) %
            keys.length
        ];
      const target = this.opened.get(next);
      if (target) await this.activate(target);
    }
    if (request !== 'editor_close') return;
    const target = this.opened.get(key);
    if (!target) return;
    if (target.kind === 'symbol') {
      const previous = this.opened.get(this.active);
      if (key !== this.active && !(await this.activate(target))) return;
      const choice = this.snapshot?.symbol_tab?.dirty ? await this.closeChoice('symbol') : 'close';
      if (choice === 'cancel') {
        if (previous && keyOf(previous) !== this.active) await this.activate(previous);
        return;
      }
      if (choice === 'save')
        await this.apply(
          await send({
            type: 'action',
            context: this.context(),
            action: 'document.save',
            input: inputId(),
          }),
        );
      await this.apply(
        await send({
          type: 'action',
          context: this.context(),
          action: choice === 'discard' ? 'symbol.discard' : 'symbol.close',
          input: inputId(),
        }),
      );
      const adjacent = keys[keys.indexOf(key) + 1] ?? keys[keys.indexOf(key) - 1];
      const next = previous && keyOf(previous) !== key ? previous : this.opened.get(adjacent);
      if (next) await this.activate(next);
      this.tabs.focusActive();
      return;
    }
    if (target.kind === 'template') {
      const previous = this.opened.get(this.active);
      if (key !== this.active && !(await this.activate(target))) return;
      const choice = this.snapshot?.template_tab?.dirty ? await this.closeChoice() : 'close';
      if (choice === 'cancel') {
        if (previous && keyOf(previous) !== this.active) await this.activate(previous);
        this.tabs.focusActive();
        return;
      }
      if (choice === 'save') {
        await this.apply(
          await send({
            type: 'action',
            context: this.context(),
            action: 'document.save',
            input: inputId(),
          }),
        );
      }
      await this.apply(
        await send({
          type: 'action',
          context: this.context(),
          action: choice === 'discard' ? 'template.discard' : 'template.close',
          input: inputId(),
        }),
      );
      this.tabs.focusActive();
      return;
    }
    if (key === this.active) {
      const adjacent = keys[keys.indexOf(key) + 1] ?? keys[keys.indexOf(key) - 1];
      if (
        !(await this.activate(
          this.opened.get(adjacent) ?? { kind: 'empty', project: this.snapshot!.project_handle },
        ))
      )
        return;
    }
    if (
      target.kind === 'sheet' &&
      target.sheet === this.sheets.id &&
      this.snapshot?.template_editor
    )
      this.sheets.show('');
    this.closed.add(key);
    this.opened.delete(key);
    if (this.snapshot) this.update(this.snapshot);
    this.tabs.focusActive();
  }
  private closeChoice(kind = 'template'): Promise<'save' | 'discard' | 'cancel'> {
    const dialog = element('dialog', 'editor-close-dialog');
    dialog.setAttribute('aria-label', `Close ${kind} draft`);
    dialog.append(element('p', '', `Save a revision before closing this ${kind} draft?`));
    return new Promise((resolve) => {
      const finish = (choice: 'save' | 'discard' | 'cancel') => {
        dialog.close();
        dialog.remove();
        resolve(choice);
      };
      for (const [label, choice] of [
        ['Save revision', 'save'],
        ['Discard draft', 'discard'],
        ['Cancel', 'cancel'],
      ] as const) {
        const button = element('button', 'plain', label);
        button.addEventListener('click', () => finish(choice));
        dialog.append(button);
      }
      dialog.addEventListener('cancel', (event) => {
        event.preventDefault();
        finish('cancel');
      });
      this.shell.app.append(dialog);
      dialog.showModal();
    });
  }
}
