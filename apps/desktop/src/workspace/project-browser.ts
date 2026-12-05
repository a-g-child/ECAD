/** Application-level project discovery. The native host owns file access and replacement. */
import { invoke } from '@tauri-apps/api/core';
import { chooseFile, errorText, native, windowReply, type WindowReply } from '../bridge/transport';
import type { Reply, Snapshot } from '../bridge/types';
import { element } from '../shared/controls/ui';

export function showProjectBrowser(
  host: HTMLElement,
  snapshot: Snapshot,
  apply: (reply: Reply) => Promise<void>,
  create: () => void,
) {
  if (host.querySelector('.project-browser[open]')) return;
  const dialog = element('dialog', 'settings-dialog project-browser');
  dialog.setAttribute('aria-label', 'Project explorer');
  dialog.dataset.project = snapshot.project_handle;
  const body = element('div', 'settings-form');
  const search = element('input', 'property-input');
  search.type = 'search';
  search.placeholder = 'Search by project name or path';
  search.setAttribute('aria-label', 'Search projects');
  const list = element('div', 'project-browser-results');
  const message = element('p', 'settings-note');
  message.setAttribute('role', 'status');
  const actions = element('div', 'settings-actions');
  let files: string[] = native || !snapshot.path ? [] : [snapshot.path];
  let revision = '';
  let pending = false;
  const run = async (operation: () => Promise<void>) => {
    if (pending) return;
    pending = true;
    actions.inert = list.inert = true;
    try {
      await operation();
    } catch (error) {
      message.textContent = errorText(error);
    } finally {
      pending = false;
      actions.inert = list.inert = false;
    }
  };
  const open = async (path?: string) => {
    if (path && path === snapshot.path) {
      dialog.close();
      return;
    }
    const reply = path
      ? windowReply(await invoke<WindowReply>('open_catalogue_project', { path, revision }))
      : await chooseFile(false);
    if (reply) {
      await apply(reply);
      if (dialog.open) dialog.close();
    }
  };
  const render = () => {
    const query = search.value.trim().toLocaleLowerCase();
    const matches = files.filter((path) => path.toLocaleLowerCase().includes(query));
    list.replaceChildren();
    for (const path of matches) {
      const name = path.split(/[\\/]/).pop() || path;
      const row = element('button', 'project-browser-row');
      row.append(element('strong', '', name), element('small', '', path));
      row.onclick = () => void run(() => open(path));
      list.append(row);
    }
    message.textContent = matches.length
      ? ''
      : files.length
        ? 'No matching projects.'
        : 'Add a project folder or browse for a project file.';
  };
  const load = async (addFolder: boolean) => {
    const result = await invoke<{ files: string[]; revision: string }>('project_catalogue', {
      addFolder,
    });
    files = result.files;
    revision = result.revision;
    render();
  };
  search.oninput = render;
  search.onkeydown = (event) => {
    if (event.isComposing || event.repeat) return;
    const first = list.querySelector('button');
    if (event.key === 'Enter' && first) {
      event.preventDefault();
      first.click();
    }
    if (event.key === 'ArrowDown' && first) {
      event.preventDefault();
      first.focus();
    }
  };
  for (const [label, operation] of [
    ['Add folder…', () => load(true)],
    ['Browse…', () => open()],
    [
      'New project…',
      async () => {
        dialog.close();
        create();
      },
    ],
    ['Close', async () => dialog.close()],
  ] as const) {
    const button = element('button', 'plain', label);
    button.disabled = !native && (label === 'Add folder…' || label === 'Browse…');
    button.onclick = () => void run(operation);
    actions.append(button);
  }
  dialog.oncancel = (event) => {
    if (pending) event.preventDefault();
  };
  dialog.onclose = () => dialog.remove();
  body.append(element('h2', '', 'Project explorer'), search, list, message, actions);
  dialog.append(body);
  host.append(dialog);
  dialog.showModal();
  search.focus();
  if (native) void run(() => load(false));
  else render();
}
