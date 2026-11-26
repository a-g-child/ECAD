/** Modeless native cable catalogue. Project handoffs are delivered to the drawing window by the host. */
import './workspace/appearance-preferences';
import './style.css';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type { Context } from './bridge/types';
import { send, errorText, syncInput } from './bridge/transport';
import { validateWindowState } from './workspace/library-window-state';
import { CableLibrary } from './workspace/cable-library';

let context: Context | null = null;
const catalogue = new CableLibrary({
  app: document.querySelector<HTMLElement>('#app')!,
  context: () => context,
  canUse: () => !!context?.view && !context.editor,
  apply: async () => {},
  changed: () => {},
  closeWindow: () => invoke('close_library_window'),
});

let opening = '';
let refreshing = false;
let queued = false;
async function refresh() {
  queued = true;
  if (refreshing) return;
  refreshing = true;
  try {
    while (queued) {
      queued = false;
      const state = validateWindowState(await invoke('library_state'));
      syncInput(state.reply.snapshot.next_input);
      context = state.context;
      catalogue.updateContext();
      if (opening === state.opening) continue;
      if (!catalogue.active || state.new_cable) {
        const reply = await send({ type: 'cable_library', request: { operation: 'query' } });
        if (!reply.cable_library) throw new Error('Missing cable catalogue');
        catalogue.open(reply.cable_library, state.new_cable && !reply.cable_library.pending);
      }
      opening = state.opening;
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
