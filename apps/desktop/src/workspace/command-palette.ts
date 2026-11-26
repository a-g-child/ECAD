/** Registry search captures its original targets before opening the modal surface. */
import type { Context, DesignSearchRow, Snapshot } from '../bridge/types';
import type { Shell } from './shell';
import { element } from '../shared/controls/ui';
import { actionReason } from './action-controls';
import { searchCommands } from './command-search';
import { segmentedChoice } from '../shared/controls/segmented-choice';
import {
  currentSearch,
  matchingDesignGroups,
  designKey,
  designId,
  identitySuffix,
  searchDesignObjects,
  type SearchCapture,
} from './design-search';
export class CommandPalette {
  private captured: Context | null = null;
  private editor = 'drawing';
  private composing = false;
  private summary = element('p', 'palette-status');
  private mode = segmentedChoice(
    'Search in',
    [
      { value: 'commands', label: 'Commands' },
      { value: 'objects', label: 'Design objects' },
    ],
    () => this.render(),
  );
  private searchCapture: SearchCapture | null = null;
  private objects: DesignSearchRow[] = [];
  private recent: string[] = [];
  private searchState = '';
  private renderGeneration = 0;
  constructor(
    private shell: Shell,
    private owner: {
      snapshot: () => Snapshot | null;
      context: () => Context;
      available: (id: string, enabled: boolean) => boolean;
      navigationReason: () => string;
      navigate: (row: DesignSearchRow, captured: SearchCapture) => Promise<void>;
      action: (id: string, captured?: Context) => void;
    },
  ) {
    shell.palette.setAttribute('aria-label', 'Search commands');
    shell.results.id = 'command-search-results';
    this.summary.id = 'command-search-status';
    this.summary.setAttribute('role', 'status');
    shell.search.setAttribute('aria-controls', shell.results.id);
    shell.search.setAttribute('aria-describedby', this.summary.id);
    this.mode.root.classList.add('palette-mode');
    shell.search.before(this.mode.root);
    shell.search.after(this.summary);
    shell.search.addEventListener('input', () => {
      if (!this.composing) this.render();
    });
    shell.search.addEventListener('compositionstart', () => {
      this.composing = true;
    });
    shell.search.addEventListener('compositionend', () => {
      this.composing = false;
      this.render();
    });
    shell.palette.addEventListener('cancel', (event) => {
      if (this.composing) event.preventDefault();
    });
    shell.palette.addEventListener('keydown', (event) => this.key(event));
  }
  open() {
    const shell = this.shell;
    this.captured = structuredClone(this.owner.context());
    const snapshot = this.owner.snapshot();
    this.editor = snapshot?.symbol_editor
      ? 'symbol'
      : snapshot?.template_editor
        ? 'template'
        : 'drawing';
    this.composing = false;
    this.mode.value = 'commands';
    this.searchCapture = snapshot
      ? { project: snapshot.project_handle, context: structuredClone(this.captured) }
      : null;
    this.objects = structuredClone(snapshot?.design_search ?? []);
    shell.search.value = '';
    this.render();
    shell.palette.showModal();
    shell.search.focus();
  }
  render() {
    const generation = ++this.renderGeneration;
    const captured = this.captured ? structuredClone(this.captured) : undefined;
    const shell = this.shell;
    shell.results.replaceChildren();
    const objects = this.mode.value === 'objects';
    shell.search.setAttribute('aria-label', objects ? 'Search design objects' : 'Search commands');
    shell.search.placeholder = objects
      ? 'Device, designation, wire number, cable or sheet…'
      : 'Search commands…';
    if (objects) {
      this.renderObjects();
      return;
    }
    const matches = searchCommands(
      this.owner.snapshot()?.actions ?? [],
      shell.search.value,
      this.editor,
    );
    const useRecent = !shell.search.value.trim() && this.recent.length > 0;
    if (useRecent)
      matches.sort((a, b) => {
        const ai = this.recent.indexOf(a.action.id),
          bi = this.recent.indexOf(b.action.id);
        return (ai < 0 ? this.recent.length : ai) - (bi < 0 ? this.recent.length : bi);
      });
    let recentHeading = false,
      commandHeading = false;
    let unavailable = 0;
    for (const { action: definition, location } of matches) {
      if (useRecent) {
        const recent = this.recent.includes(definition.id);
        if (recent && !recentHeading) {
          shell.results.append(
            element('h3', 'palette-group-heading', 'Recently chosen · this session'),
          );
          recentHeading = true;
        }
        if (!recent && !commandHeading) {
          shell.results.append(element('h3', 'palette-group-heading', 'Commands'));
          commandHeading = true;
        }
      }
      const button = element('button', 'palette-item');
      button.type = 'button';
      button.dataset.command = definition.id;
      button.setAttribute('aria-label', definition.label);
      button.disabled = !this.owner.available(definition.id, definition.enabled);
      const reason = button.disabled ? actionReason(definition.reason) : '';
      if (button.disabled) unavailable++;
      button.append(
        element('span', 'palette-title', definition.label),
        element('kbd', '', definition.shortcuts.join(' / ')),
        element('span', 'palette-location', location),
        element('span', 'palette-description', definition.description ?? ''),
        element('span', 'palette-reason', reason),
      );
      button.title = [definition.label, location, definition.description, reason]
        .filter(Boolean)
        .join('\n');
      button.addEventListener('click', () => {
        if (this.composing || !shell.palette.open || generation !== this.renderGeneration) return;
        if (definition.id !== 'workspace.palette')
          this.recent = [definition.id, ...this.recent.filter((id) => id !== definition.id)].slice(
            0,
            8,
          );
        shell.palette.close();
        void this.owner.action(definition.id, captured);
      });
      shell.results.append(button);
    }
    this.summary.textContent = `${matches.length} command${matches.length === 1 ? '' : 's'} · ${unavailable} unavailable · ↓ browse · Enter run`;
    if (!matches.length)
      shell.results.append(
        element('p', 'palette-empty', 'No commands match. Try a name, keyword or ribbon group.'),
      );
  }
  private objectReason() {
    if (!this.owner.snapshot()?.design_search)
      return 'Project search data is unavailable. Reload the desktop.';
    return !this.searchCapture ||
      !currentSearch(this.searchCapture, this.owner.snapshot(), this.owner.context())
      ? 'The project or search context changed. Close and reopen search.'
      : this.owner.navigationReason();
  }
  /** Refresh guards on host changes without replacing the captured result identities. */
  sync() {
    if (this.mode.value === 'objects' && this.objectReason() !== this.searchState) this.render();
  }
  private renderObjects() {
    const shell = this.shell,
      reason = this.objectReason();
    const generation = this.renderGeneration;
    const captured = this.searchCapture ? structuredClone(this.searchCapture) : null;
    this.searchState = reason;
    const matches = searchDesignObjects(this.objects, shell.search.value),
      shown = matches.slice(0, 100);
    for (const [category, name] of matchingDesignGroups(shown, shell.search.value)) {
      const rows = shown.filter((row) => row.category === category);
      if (!rows.length) continue;
      const group = element('section', 'palette-object-group');
      group.setAttribute('aria-label', name);
      group.append(element('h3', 'palette-group-heading', name));
      for (const row of rows) {
        const button = element('button', 'palette-item');
        const action = row.target.kind === 'sheet' ? 'Open sheet' : 'Reveal in Electrical explorer';
        button.type = 'button';
        button.dataset.designResult = designKey(row);
        button.disabled = !!reason;
        button.setAttribute(
          'aria-label',
          `${row.label}, ${name}, ${row.context}, ID ${designId(row)}`,
        );
        button.append(
          element('span', 'palette-title', row.label),
          element('small', '', category === 'wire' ? 'Conductor' : name),
          element(
            'span',
            'palette-location',
            `${row.context} · ID ${identitySuffix(row, this.objects)}`,
          ),
          element('span', 'palette-description', action),
        );
        button.title = `${row.label}\n${row.context}\n${designKey(row)}\n${reason || action}`;
        button.setAttribute('aria-description', reason || action);
        button.addEventListener('click', () => {
          if (this.composing || !shell.palette.open || generation !== this.renderGeneration) return;
          if (this.objectReason()) {
            this.render();
            return;
          }
          if (!captured) return;
          shell.palette.close();
          void this.owner.navigate(structuredClone(row), structuredClone(captured));
        });
        group.append(button);
      }
      shell.results.append(group);
    }
    this.summary.textContent =
      reason ||
      `${matches.length} design object${matches.length === 1 ? '' : 's'} in this project${matches.length > shown.length ? ` · first ${shown.length} shown; refine your search` : ''} · ↓ browse · Enter open`;
    if (!matches.length)
      shell.results.append(
        element(
          'p',
          'palette-empty',
          'No design objects match. Try a designation, wire number, cable or sheet.',
        ),
      );
  }
  private key(event: KeyboardEvent) {
    if (
      this.composing ||
      event.isComposing ||
      (event.target as HTMLElement).matches('input[type="radio"]')
    )
      return;
    if (
      event.repeat &&
      (event.key === 'Enter' || (event.key === ' ' && event.target !== this.shell.search))
    ) {
      event.preventDefault();
      return;
    }
    if (event.ctrlKey || event.metaKey || event.altKey) return;
    const shell = this.shell;
    const buttons = [...shell.results.querySelectorAll<HTMLButtonElement>('button:not(:disabled)')];
    const index = buttons.indexOf(document.activeElement as HTMLButtonElement);
    if (event.key === 'Enter' && event.target === shell.search) {
      event.preventDefault();
      // An unavailable top match must not run an unrelated, lower-ranked command.
      shell.results.querySelector<HTMLButtonElement>('button')?.click();
    } else if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
      event.preventDefault();
      if (event.key === 'ArrowUp' && index <= 0) shell.search.focus();
      else buttons[event.key === 'ArrowDown' ? (index + 1) % buttons.length : index - 1]?.focus();
    }
  }
}
