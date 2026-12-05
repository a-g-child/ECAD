/** Modeless native mapper; every operation uses the shared document owner and input stream. */
import './workspace/appearance-preferences';
import './style.css';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type { Context } from './bridge/types';
import { syncInput, errorText } from './bridge/transport';
import { validateWindowState } from './workspace/library-window-state';
import { SymbolPartMappingEditor } from './workspace/symbol-part-mapping';
let context: Context | null = null;
let opening = '';
let running = false,
  queued = false;
const editor = new SymbolPartMappingEditor({
  context: () => context,
  close: () => invoke('close_library_window'),
});
const app = document.querySelector('#app')!;
app.classList.add('symbol-part-mapping-window');
app.append(editor.root);
async function refresh() {
  queued = true;
  if (running) return;
  running = true;
  try {
    while (queued) {
      queued = false;
      const state = validateWindowState(await invoke('library_state'));
      syncInput(state.reply.snapshot.next_input);
      context = state.context;
      editor.updateContext();
      if (state.opening !== opening && !editor.pendingFields) {
        opening = state.opening;
        await editor.load(state.mapping_symbol, state.mapping_part);
      }
    }
  } catch (e) {
    editor.showError(errorText(e));
  } finally {
    running = false;
  }
}
await listen('ecad:library-refresh', () => void refresh());
await listen<string>('ecad:close-blocked', (event) => editor.showError(event.payload));
await refresh();
