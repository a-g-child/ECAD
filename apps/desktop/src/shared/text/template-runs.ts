/** Template adapter for the shared literal/variable text-content editor. */
import { TextContentEditor } from './text-content';
import type { TemplateRun, SheetField } from '../../bridge/types';
export class TemplateRuns extends TextContentEditor {
  constructor(runs: TemplateRun[], changed: () => void, fields: SheetField[] = []) {
    super(runs, changed, { fields });
  }
}
