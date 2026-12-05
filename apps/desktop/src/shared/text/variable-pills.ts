/** Display recognised runs over the native textarea, which owns focus, clipboard and undo. */
import { element } from '../controls/ui';
import { parseTemplateText } from './template-text-codec';

export function variablePills(text: HTMLTextAreaElement, labels: ReadonlyMap<string, string>) {
  const root = element('span', 'variable-pill-editor');
  const mirror = element('span', 'variable-pill-mirror');
  mirror.setAttribute('aria-hidden', 'true');
  root.append(text, mirror);
  const pills: { start: number; end: number; badge: HTMLElement }[] = [];
  let composing = false;

  function highlight() {
    for (const { start, end, badge } of pills)
      badge.classList.toggle('selected', text.selectionStart < end && text.selectionEnd > start);
  }
  function scroll() {
    if (text.clientWidth) {
      // Exclude native scrollbars while letting the overlay resize with the field.
      mirror.style.right = text.offsetWidth - text.clientWidth - text.clientLeft + 'px';
      mirror.style.bottom = text.offsetHeight - text.clientHeight - text.clientTop + 'px';
    }
    mirror.scrollTop = text.scrollTop;
    mirror.scrollLeft = text.scrollLeft;
  }
  function render() {
    pills.length = 0;
    mirror.replaceChildren();
    let cursor = 0;
    parseTemplateText(text.value, (key, start, end) => {
      const label = labels.get(key);
      if (label === undefined) return;
      mirror.append(text.value.slice(cursor, start));
      // The underlying token sets the exact width of the native selection and caret stops.
      const slot = element('span', 'variable-pill-slot', text.value.slice(start, end));
      const badge = element('span', 'variable-pill', label);
      slot.append(badge);
      mirror.append(slot);
      pills.push({ start, end, badge });
      cursor = end;
    });
    if (pills.length) mirror.append(text.value.slice(cursor) + '\u200b');
    highlight();
    scroll();
  }

  // Expand a partial selection or a deletion next to a pill before the native edit.
  // Leaving the edit itself to the browser preserves its local text undo history.
  function expand(backward = false, forward = false) {
    if (composing) return;
    const a = text.selectionStart,
      b = text.selectionEnd;
    let first = a,
      last = b;
    for (const { start, end } of pills) {
      if (
        (a < end && b > start) ||
        (a === b && ((backward && a === end) || (forward && a === start)))
      ) {
        first = Math.min(first, start);
        last = Math.max(last, end);
      }
    }
    if (first !== a || last !== b) text.setSelectionRange(first, last, text.selectionDirection);
  }
  text.addEventListener('keydown', (e) => {
    if (composing || e.isComposing) return;
    if (e.key === 'Backspace' || e.key === 'Delete') {
      expand(e.key === 'Backspace', e.key === 'Delete');
    } else if (
      !e.altKey &&
      !e.metaKey &&
      !e.ctrlKey &&
      (e.key === 'ArrowLeft' || e.key === 'ArrowRight')
    ) {
      const left = e.key === 'ArrowLeft';
      const a = text.selectionStart,
        b = text.selectionEnd;
      if (a !== b && !e.shiftKey) return;
      const backward = text.selectionDirection === 'backward';
      const moving = backward ? a : b;
      const pill = pills.find(({ start, end }) =>
        left ? start < moving && moving <= end : start <= moving && moving < end,
      );
      if (!pill) return;
      const next = left ? pill.start : pill.end;
      const anchor = e.shiftKey ? (backward ? b : a) : next;
      e.preventDefault();
      text.setSelectionRange(
        Math.min(anchor, next),
        Math.max(anchor, next),
        next < anchor ? 'backward' : 'forward',
      );
    }
  });
  text.addEventListener('beforeinput', (e) => {
    if (e.isComposing || e.inputType.startsWith('history')) return;
    expand(e.inputType === 'deleteContentBackward', e.inputType === 'deleteContentForward');
  });
  for (const event of ['pointerup', 'cut', 'copy', 'paste'])
    text.addEventListener(event, () => expand());
  text.addEventListener('select', highlight);
  text.addEventListener('scroll', scroll);
  text.addEventListener('compositionstart', () => {
    composing = true;
    mirror.hidden = true;
  });
  text.addEventListener('compositionend', () => {
    composing = false;
    mirror.hidden = false;
    render();
  });
  text.addEventListener('input', () => {
    if (!composing) render();
  });
  render();
  return root;
}
