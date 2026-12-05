/** Present registry availability and effective shortcut labels consistently on every action surface. */
import type { ActionRow } from '../bridge/types';
export function actionReason(reason: string | null) {
  if (!reason) return 'Unavailable for the current selection';
  const labels: Record<string, string> = {
    'Tool UI is planned': 'This tool is planned',
    NothingToUndo: 'No changes to undo',
    NothingToRedo: 'No changes to redo',
    UnsavedTemplate: 'Save a revision or discard the template draft first',
    TemplateSelection: 'Select compatible cells for this command',
    NoDocument: 'Open an applicable editor first',
    RouteSegmentsSelected: 'Clear the segment selection before editing or deleting whole objects',
    NoSelection: 'Select an object first',
    PinnedOccurrenceRequired: 'Select one pinned subsystem occurrence root',
    LocalAncestryRequired: 'Select one local subsystem root with historical ancestry',
    PhysicalTraceTargetRequired: 'Select a terminal, wire, terminal anchor or wire path',
    SingleSelectionRequired: 'Select exactly one object',
    SingleContactConnectionRequired:
      'Choose a wire or overview cable between two single-contact symbols',
    DrawingRepresentationRequired: 'This object has no drawing representation on an attached sheet',
    NoCopiedSheet: 'Copy a sheet first',
    NoSheet: 'Open a sheet first',
    NoDrawingView: 'Open an editable drawing sheet first',
    NoActiveTool: 'No active tool',
    ProjectTreeRequired: 'Use the Pages tree to copy or paste a sheet',
    CanvasRequired: 'Focus the drawing canvas first',
    TextEditorOwnsUndo: 'Text editing owns undo here',
    StaleContext: 'Refresh the editor before using this command',
  };
  if (reason.startsWith('Layout(')) return 'Select compatible drawing objects in the current view';
  if (reason.startsWith('DrawingDelete: ')) return reason.slice('DrawingDelete: '.length);
  if (reason.startsWith('DrawingDelete('))
    return 'Only supported drawing representations can be deleted here';
  return labels[reason] ?? 'Unavailable in the current editor';
}
export function updateActionControls(
  root: ParentNode,
  rows: ActionRow[],
  enabled: (id: string, fallback: boolean) => boolean,
  locked: boolean,
  template: boolean,
  symbol = false,
  composing = false,
  reason: (id: string, fallback: string | null) => string | null = (_, fallback) => fallback,
  activeTool: string | null = 'select',
) {
  const definitions = new Map(rows.map((row) => [row.id, row]));
  for (const button of root.querySelectorAll<HTMLButtonElement>('button[data-action]')) {
    const id = button.dataset.action!;
    if (
      button.classList.contains('ribbon-command') &&
      (id === activeTool || button.hasAttribute('aria-pressed'))
    ) {
      const active = id === activeTool;
      button.classList.toggle('active', active);
      button.setAttribute('aria-pressed', String(active));
    }
    const definition = definitions.get(id);
    button.dataset.actionLabel ??=
      button.getAttribute('aria-label') || button.title || button.textContent || id;
    const base =
      id === 'document.save' && symbol
        ? (definition?.label ?? 'Save symbol revision to project')
        : id === 'document.save' && template
          ? 'Save template revision'
          : button.dataset.actionLabel;
    const shortcuts = definition?.shortcuts.join(' / ') ?? '';
    const label =
      button.dataset.shortcutLabel === 'true' && shortcuts ? `${base} · ${shortcuts}` : base;
    button.setAttribute('aria-label', label);
    button.disabled =
      locked ||
      (composing && id === 'workspace.ribbon.customize') ||
      !enabled(id, definition?.enabled ?? false);
    const templateDelete = template && id === 'drawing.selection.delete';
    const explanation = [
      shortcuts,
      button.dataset.controlHelp ||
        (templateDelete
          ? 'Remove the selected artwork or whole table from this template. Undo restores it.'
          : definition?.description),
      button.disabled
        ? locked
          ? 'Finish the active operation first'
          : templateDelete
            ? 'Select artwork or a whole table'
            : actionReason(reason(id, definition?.reason ?? null))
        : '',
    ]
      .filter(Boolean)
      .join('\n');
    button.title = [base, explanation].filter(Boolean).join('\n');
    button.setAttribute('aria-description', explanation);
    const row = button.closest<HTMLElement>('.ribbon-menu-row');
    if (row) row.title = button.title;
    const shortcut = button.querySelector('[data-action-shortcut]');
    if (shortcut) shortcut.textContent = shortcuts;
  }
  for (const button of root.querySelectorAll<HTMLButtonElement>('button[data-ribbon-preference]'))
    button.disabled = locked || composing || button.dataset.preferenceUnavailable === 'true';
  // Diagnostic actions query registry eligibility for their captured target on activation.
  // Active-selection eligibility must not replace that target; editor/tool locks still apply.
  for (const button of root.querySelectorAll<HTMLButtonElement>('button[data-diagnostic-action]'))
    button.disabled = locked || template || symbol;
  for (const trigger of root.querySelectorAll<HTMLButtonElement>('[data-command-menu]')) {
    const menu = document.getElementById(trigger.dataset.commandMenu!);
    const active = menu?.querySelector<HTMLButtonElement>('button.ribbon-command.active');
    if (trigger.classList.contains('ribbon-command')) {
      trigger.classList.toggle('active', !!active);
      const caption = trigger.querySelector('.ribbon-caption');
      if (caption) {
        trigger.dataset.menuCaption ??= caption.textContent ?? '';
        caption.textContent =
          active?.querySelector('.ribbon-caption')?.textContent ?? trigger.dataset.menuCaption;
      }
    }
    trigger.disabled =
      locked ||
      (trigger.dataset.customizableGroup
        ? composing
        : !menu?.querySelector('button[data-action]:not(:disabled)'));
  }
  for (const select of root.querySelectorAll<HTMLButtonElement>('[data-tool="select"]')) {
    select.disabled = locked;
    select.classList.toggle('active', activeTool === 'select');
    select.setAttribute('aria-pressed', String(activeTool === 'select'));
  }
}

/** Arrangement availability shares one set across workspace action surfaces. */
export const layoutActions = new Set([
  'drawing.selection.move',
  'drawing.selection.rotate',
  'drawing.selection.mirror',
  'drawing.selection.align',
  'drawing.selection.distribute',
]);
