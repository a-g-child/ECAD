import './workspace/appearance-preferences';
/** Detached catalogue entry: no workspace shell, canvas controllers or independent project. */
import './style.css';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { SymbolLibraryBrowser } from './editors/symbol-library/symbol-library-browser';
import type { Context, Reply } from './bridge/types';
import { errorText, syncInput, validateWindowState } from './workspace/library-window-state';
import { closeButton, element } from './shared/controls/ui';
const root = document.querySelector<HTMLElement>('#app')!;
root.className = 'symbol-library-window';
const header = element('div', 'pane-header');
const close = closeButton('Close library');
header.append(element('strong', '', 'Symbol library'), close);
let context: Context | null = null;
const browser = new SymbolLibraryBrowser({
  context: () => {
    if (!context) throw new Error('The workspace is not ready');
    return context;
  },
  apply: async (_reply: Reply) => {
    /* The host delivers editor/placement replies to the main window. */
  },
  close: async (action) => {
    if (action === 'library.symbols.place') await invoke('close_library_window');
  },
});
root.append(header, browser.root);
close.addEventListener('click', () => {
  if (browser.canClose())
    void invoke('close_library_window').catch((e) => browser.showError(errorText(e)));
});
let opening = '',
  sequence = -1n;
let loading = false,
  queued = false;
async function refresh() {
  if (loading) {
    queued = true;
    return;
  }
  loading = true;
  try {
    do {
      queued = false;
      const state = validateWindowState(await invoke('library_state'));
      if (BigInt(state.sequence) < sequence) continue;
      sequence = BigInt(state.sequence);
      context = state.context;
      syncInput(state.reply.snapshot.next_input);
      const fresh = opening === '';
      const publish = state.opening !== opening && state.publish;
      const browsing = state.opening !== opening && !state.publish;
      opening = state.opening;
      if (browsing) browser.browse(state.placing);
      if ((fresh || publish) && context && browser.canClose())
        await browser.open(context, state.reply.snapshot, publish, state.placing);
      else await browser.refresh(context, state.reply.snapshot);
    } while (queued);
  } catch (e) {
    browser.showError(errorText(e));
  } finally {
    loading = false;
  }
}
await listen('ecad:library-refresh', () => void refresh());
await listen<string>('ecad:close-blocked', (event) => browser.showError(event.payload));
await refresh();
