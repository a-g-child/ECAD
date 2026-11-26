/** Edit the literal text of one placed annotation through the captured sheet property draft. */
import type { Context } from '../../bridge/types';
import { applyTextKey, textEditor } from '../../text';
import type { SheetPropertyDraft } from './sheet-property-draft';

export function editInlineAnnotation(
  canvas: HTMLElement,
  bounds: DOMRect,
  content: string,
  captured: Context,
  draft: SheetPropertyDraft,
) {
  const dialog = document.createElement('dialog');
  dialog.className = 'inline-annotation';
  dialog.setAttribute('aria-label', 'Edit placed text');
  const field = textEditor('inline-annotation-input');
  field.setAttribute('aria-label', 'Placed text');
  field.value = content;
  dialog.append(field);
  document.body.append(dialog);
  const width = Math.min(window.innerWidth - 16, Math.max(160, bounds.width + 24));
  dialog.style.width = width + 'px';
  field.rows = Math.min(8, Math.max(2, field.value.split(/\r\n?|\n/).length));
  dialog.showModal();
  const position = () => {
    dialog.style.left =
      Math.max(8, Math.min(bounds.left - 5, window.innerWidth - dialog.offsetWidth - 8)) + 'px';
    dialog.style.top =
      Math.max(8, Math.min(bounds.top - 4, window.innerHeight - dialog.offsetHeight - 8)) + 'px';
  };
  position();
  window.addEventListener('resize', position);
  field.focus();
  field.select();
  field.addEventListener('input', () => {
    if (!draft.pending) draft.bind(captured);
    draft.stage({ drawing_text: field.value });
  });
  let finishing = false;
  async function finish(cancel: boolean) {
    if (finishing) return;
    finishing = true;
    field.readOnly = true;
    if (cancel) await draft.revert();
    else await draft.complete();
    if (draft.pending) {
      finishing = false;
      field.readOnly = false;
      field.focus();
      return;
    }
    window.removeEventListener('resize', position);
    dialog.close();
    dialog.remove();
    canvas.focus();
  }
  dialog.addEventListener('cancel', (event) => {
    event.preventDefault();
    void finish(true);
  });
  field.addEventListener('keydown', (event) => {
    if (event.isComposing) return;
    if (applyTextKey(event) || event.key === 'Tab' || event.key === 'Escape') {
      event.preventDefault();
      event.stopPropagation();
      void finish(event.key === 'Escape');
    }
  });
  dialog.addEventListener('click', (event) => {
    if (event.target === dialog) void finish(false);
  });
}
