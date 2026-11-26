import type { PropertySections } from '../../shared/controls/property-sections';
/** Navigable publication issues share the inspector and select exact local pin identities. */
import type { SymbolEditorRow } from '../../bridge/types';
import { element } from '../../shared/controls/ui';
export type SymbolIssue = SymbolEditorRow['issues'][number];
export function symbolValidation(
  view: SymbolEditorRow,
  navigate: (issue: SymbolIssue) => void,
  sections: PropertySections,
) {
  const root = element('section');
  root.setAttribute('aria-label', 'Symbol validation');
  root.tabIndex = -1;
  const section = sections.section(
    'symbol-validation',
    view.issues.length ? `${view.issues.length} issues before publication` : 'Ready to publish',
  );
  root.append(section.root);
  if (!view.issues.length)
    section.body.append(
      element(
        'p',
        'inspector-note',
        'Artwork and connection pins are ready to save as a revision.',
      ),
    );
  for (const issue of view.issues) {
    const index = view.pins.findIndex((p) => p.id === issue.pin);
    const label = issue.pin
      ? `${issue.message} · Pin ${view.pins[index]?.label.trim() ? view.pins[index].label : `(${index + 1}, unlabelled)`}`
      : issue.message;
    const button = element('button', 'plain', label);
    button.type = 'button';
    button.dataset.symbolIssue = issue.field;
    if (issue.pin) button.dataset.issuePin = issue.pin;
    button.addEventListener('click', () => navigate(issue));
    section.body.append(button);
  }
  return root;
}
