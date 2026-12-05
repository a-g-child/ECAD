/** Template selection adapts the shared captured registry eligibility query. */
import { CapturedActionState } from '../../shared/tools/action-state';
export class TemplateActionState extends CapturedActionState {
  constructor(changed: () => void) {
    super(changed, 'template_actions', [
      'template.cell.split',
      'template.cells.merge',
      'drawing.selection.delete',
    ]);
  }
}
