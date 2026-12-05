/** Modeless manufacturer catalogue sharing the main document through the native host. */
import './workspace/appearance-preferences';
import './style.css';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type { Context } from './bridge/types';
import { send, errorText, syncInput } from './bridge/transport';
import { validateWindowState } from './workspace/library-window-state';
import { ManufacturerLibrary } from './workspace/manufacturer-library';

let context: Context | null = null;
let refreshing = false;
let queued = false;
let sequence = -1n;
const catalogue = new ManufacturerLibrary({
  app: document.querySelector<HTMLElement>('#app')!,
  context: () => context,
  apply: async () => {
    void refresh();
  },
  changed: () => {},
  closeWindow: () => invoke('close_library_window'),
});
async function refresh() {
  queued = true;
  if (refreshing) return;
  refreshing = true;
  try {
    while (queued) {
      queued = false;
      const state = validateWindowState(await invoke('library_state'));
      if (BigInt(state.sequence) < sequence) continue;
      sequence = BigInt(state.sequence);
      syncInput(state.reply.snapshot.next_input);
      context = state.context;
      catalogue.updateContext();
      const reply = await send({ type: 'manufacturer_library', request: { operation: 'query' } });
      if (!reply.manufacturer_library) throw new Error('Missing manufacturer catalogue');
      if (!catalogue.active) catalogue.open(reply.manufacturer_library);
      else catalogue.refresh(reply.manufacturer_library);
    }
  } catch (error) {
    catalogue.showError(errorText(error));
    if (!catalogue.active) document.querySelector('#app')!.textContent = errorText(error);
  } finally {
    refreshing = false;
  }
}
await listen('ecad:library-refresh', () => void refresh());
await listen<string>('ecad:close-blocked', (event) => catalogue.showError(event.payload));
await refresh();
