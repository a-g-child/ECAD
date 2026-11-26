import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import {
  native,
  nativeClient,
  windowReply,
  type WindowReply,
  errorText,
} from '../bridge/transport';
/** Reusable browser host: detached native window, with an in-app browser fallback. */
import { SymbolLibraryBrowser } from '../editors/symbol-library/symbol-library-browser';
import { closeButton, element } from '../shared/controls/ui';
import type { Context, Snapshot, Reply } from '../bridge/types';
export class SymbolLibraryDialog {
  private dialog = element('dialog', 'settings-dialog symbol-library-dialog');
  private browser: SymbolLibraryBrowser;
  private capture = '';
  private syncing = false;
  private desired: { context: Context; blocked: boolean } | null = null;
  constructor(owner: { apply: (reply: Reply) => Promise<void>; context: () => Context }) {
    if (native) {
      void listen<WindowReply>('ecad:workspace-reply', (event) => {
        void owner.apply(windowReply(event.payload)).catch((e) => console.error(errorText(e)));
      });
    }
    this.dialog.setAttribute('aria-label', 'Symbol library');
    this.dialog.dataset.focus = 'workspace';
    this.browser = new SymbolLibraryBrowser({ ...owner, close: () => this.dialog.close() });
    const header = element('div', 'pane-header');
    const close = closeButton('Close library');
    close.addEventListener('click', () => {
      if (this.browser.canClose()) this.dialog.close();
    });
    this.dialog.addEventListener('cancel', (event) => {
      event.preventDefault();
      if (this.browser.canClose()) this.dialog.close();
    });
    header.append(element('strong', '', 'Symbol library'), close);
    this.dialog.append(header, this.browser.root);
    document.body.append(this.dialog);
  }
  async open(context: Context, snapshot: Snapshot, publish = false, placing = false) {
    if (native) {
      await invoke('open_symbol_library', {
        context: { ...context, focus: 'workspace' },
        client: await nativeClient(),
        publish,
        placing,
      });
      return;
    }
    if (this.dialog.open) {
      this.dialog.focus();
      return;
    }
    this.dialog.showModal();
    await this.browser.open(context, snapshot, publish, placing);
  }
  sync(context: Context, blocked: boolean) {
    if (!native) return;
    const value = { context: { ...context, focus: 'workspace' }, blocked };
    const key = JSON.stringify(value);
    if (key === this.capture) return;
    this.capture = key;
    this.desired = value;
    void this.flushContext();
  }
  private async flushContext() {
    if (this.syncing) return;
    this.syncing = true;
    try {
      while (this.desired) {
        const value = this.desired;
        this.desired = null;
        try {
          await invoke('library_context', { ...value, client: await nativeClient() });
        } catch {
          this.capture = ''; /* A newer snapshot/context will retry stale captures. */
        }
      }
    } finally {
      this.syncing = false;
    }
  }
}
