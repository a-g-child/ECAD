/** Modeless catalogue for the draft owned by the main template editor. */
import './workspace/appearance-preferences';
import './style.css';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { errorText, inputId, send, syncInput } from './bridge/transport';
import type { Context, SavedTemplateRow, TemplateVariant } from './bridge/types';
import { TemplateCatalogue } from './editors/template/template-catalogue';
import { templateCaption } from './shared/controls/saved-template-chooser';
import { closeButton, element } from './shared/controls/ui';
import { renderTemplatePaper } from './template-preview';
import { validateWindowState } from './workspace/library-window-state';

const root = document.querySelector<HTMLElement>('#app')!;
root.className = 'symbol-library-window';
const header = element('header', 'pane-header');
const close = closeButton('Close library');
close.onclick = () => void invoke('close_library_window').catch(showError);
header.append(element('strong', '', 'Drawing template library'), close);
const details = element('section', 'template-library-details');
const caption = element('h2');
const paper = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
paper.setAttribute('role', 'img');
paper.setAttribute('aria-label', 'Saved template preview');
details.append(caption, paper);
const message = element('div', 'settings-error');
message.setAttribute('role', 'status');
function showError(error: unknown) {
  message.textContent = errorText(error);
}

let selected: string | undefined;
async function preview(row?: SavedTemplateRow) {
  if (row?.key === selected) return;
  selected = row?.key;
  paper.replaceChildren();
  caption.textContent = row ? templateCaption(row) : '';
  if (!row) return;
  try {
    const variant = await invoke<TemplateVariant>('template_library_preview', { key: row.key });
    if (selected !== row.key) return;
    renderTemplatePaper(paper, variant);
    paper.setAttribute(
      'viewBox',
      `-5 -5 ${Number(row.width) / 1000 + 10} ${Number(row.height) / 1000 + 10}`,
    );
  } catch (error) {
    if (selected === row.key) {
      selected = undefined;
      showError(error);
    }
  }
}

let context: Context | null = null;
let working = false;
const catalogue = new TemplateCatalogue(async (action, source) => {
  if (!context || working) return;
  working = true;
  catalogue.lock(true);
  message.textContent = '';
  try {
    await send({
      type: 'template_operation',
      context,
      action,
      source: source ?? null,
      values: null,
      input: inputId(),
    });
  } catch (error) {
    showError(error);
  } finally {
    working = false;
    await refresh();
  }
}, preview);
const content = element('div', 'template-library-content');
content.append(catalogue.root, details);
root.append(header, content, message);
let request = 0;
async function refresh() {
  const current = ++request;
  try {
    const state = validateWindowState(await invoke('library_state'));
    if (current !== request) return;
    syncInput(state.reply.snapshot.next_input);
    const view = state.reply.snapshot.template_editor;
    if (!view) {
      await invoke('close_library_window');
      return;
    }
    context = state.context?.editor ? state.context : null;
    catalogue.update(view);
    catalogue.lock(!context || working);
    if (view.catalog_error) showError(view.catalog_error);
  } catch (error) {
    if (current === request) {
      context = null;
      catalogue.lock(true);
      showError(error);
    }
  }
}
await listen('ecad:library-refresh', () => void refresh());
await refresh();
