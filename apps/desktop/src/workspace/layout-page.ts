/** Preview pane visibility through the shared workspace owner; cancellation never edits a document. */
import { element } from '../shared/controls/ui';
import { segmentedChoice } from '../shared/controls/segmented-choice';
import { defaultLayout } from './layout-preferences';
import type { WorkspacePanes } from './workspace-panes';
import { preferenceField } from './preference-page';

export class LayoutPage {
  readonly id = 'layout';
  readonly label = 'Layout';
  readonly description = 'Choose a workspace layout and visible panes.';
  readonly icon = 'layout' as const;
  readonly keywords =
    'ribbon panels sidebar explorer properties inspector drafting inspecting custom';
  readonly root = element('div', 'settings-form');
  private dirty = false;
  private resetPending = false;
  private ribbon = element('input');
  private explorer = element('input');
  private properties = element('input');
  private choice = segmentedChoice<'drafting' | 'inspecting' | 'custom'>(
    'Workspace layout',
    [
      { value: 'drafting', label: 'Drafting' },
      { value: 'inspecting', label: 'Inspecting' },
      { value: 'custom', label: 'Custom' },
    ],
    () => {
      if (this.choice.value !== 'custom') {
        this.explorer.checked = true;
        this.properties.checked = this.choice.value === 'inspecting';
      }
      this.preview();
    },
  );
  constructor(private panes: WorkspacePanes) {
    this.root.append(
      preferenceField('Layout', this.choice.root, 'drafting inspecting custom presets'),
    );
    for (const [label, input] of [
      ['Show ribbon commands', this.ribbon],
      ['Show explorer pane', this.explorer],
      ['Show properties pane', this.properties],
    ] as const) {
      const row = element('label', 'preference-setting preference-checkbox');
      row.dataset.preferenceKeywords = label;
      input.type = 'checkbox';
      input.addEventListener('change', () => {
        if (input !== this.ribbon) this.choice.value = 'custom';
        this.preview();
      });
      row.append(input, element('span', '', label));
      this.root.append(row);
    }
    this.root.append(
      element(
        'p',
        'settings-note',
        'Drafting keeps more space for the drawing. Inspecting shows both panes. Preview changes the workspace; Cancel restores the applied layout.',
      ),
    );
  }
  get issue() {
    return this.resetPending
      ? 'Reset is pending. Apply replaces saved layout preferences.'
      : this.panes.preferenceIssue;
  }
  load() {
    const v = this.panes.preferenceValue;
    this.ribbon.checked = !v.ribbon;
    this.explorer.checked = !v.explorer;
    this.properties.checked = !v.properties;
    this.choice.value = v.explorer ? 'custom' : v.properties ? 'drafting' : 'inspecting';
    this.dirty = this.resetPending = false;
  }
  reset() {
    const v = defaultLayout();
    this.ribbon.checked = !v.ribbon;
    this.explorer.checked = !v.explorer;
    this.properties.checked = !v.properties;
    this.choice.value = 'inspecting';
    this.resetPending = true;
    this.preview();
  }
  private preview() {
    this.dirty = true;
    this.panes.previewPreference({
      ...(this.resetPending ? defaultLayout() : this.panes.preferenceValue),
      ribbon: !this.ribbon.checked,
      explorer: !this.explorer.checked,
      properties: !this.properties.checked,
    });
  }
  apply() {
    if (this.dirty)
      this.panes.applyPreference(
        {
          ...(this.resetPending ? defaultLayout() : this.panes.preferenceValue),
          ribbon: !this.ribbon.checked,
          explorer: !this.explorer.checked,
          properties: !this.properties.checked,
        },
        this.resetPending,
      );
  }
}
