/** Search reveals exact project targets through existing registry/editor navigation owners. */
import type { Context, DesignSearchRow, Snapshot } from '../bridge/types';
import { currentSearch, designKey, type SearchCapture } from './design-search';
export class DesignSearchNavigation {
  constructor(
    private owner: {
      snapshot: () => Snapshot | null;
      context: () => Context;
      pending: () => boolean;
      blocked: () => boolean;
      run: (operation: () => Promise<void>) => Promise<void>;
      dispatch: (id: string, context: Context) => Promise<void>;
      openSheet: (id: string, captured: SearchCapture) => Promise<boolean>;
      status: (message: string, error?: boolean) => void;
    },
  ) {}
  reason() {
    const snapshot = this.owner.snapshot();
    return snapshot?.symbol_editor || snapshot?.template_editor
      ? 'Return to a drawing sheet before navigating project search results.'
      : this.owner.pending()
        ? 'Finish or revert pending input before opening a design result.'
        : '';
  }
  async open(row: DesignSearchRow, captured: SearchCapture) {
    const snapshot = this.owner.snapshot();
    if (
      !currentSearch(captured, snapshot, this.owner.context()) ||
      !snapshot?.design_search?.some((candidate) => designKey(candidate) === designKey(row))
    ) {
      this.owner.status('The project or search context changed. Close and reopen search.', true);
      return;
    }
    const reason = this.reason();
    if (reason || this.owner.blocked()) {
      this.owner.status(
        reason || 'Finish the active operation before navigating search results.',
        true,
      );
      return;
    }
    if (row.target.kind === 'sheet') {
      await this.owner.openSheet(row.target.id, captured);
    } else {
      const context = {
        ...structuredClone(captured.context),
        selection: [row.target.target],
        focus: 'workspace',
      };
      await this.owner.run(() => this.owner.dispatch('selection.find_in_explorer', context));
    }
  }
}
