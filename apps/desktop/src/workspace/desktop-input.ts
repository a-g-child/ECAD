/** One desktop input owner protects text/IME and forwards native/browser keys to the core router. */
import type { Context, Reply, Snapshot } from '../bridge/types';
import type { DrawingCanvas } from '../canvas';
import type { SheetTools } from '../editors/sheet/sheet-tools';
import type { TemplateEditor } from '../editors/template/template-editor';
import { inputId, send } from '../bridge/transport';
export class DesktopInput {
  focus = 'canvas';
  composing = false;
  pendingSequence = false;
  constructor(
    private owner: {
      snapshot: () => Snapshot | null;
      controls: () => void;
      context: () => Context;
      blocked: () => boolean;
      template: () => TemplateEditor;
      drawing: DrawingCanvas;
      tools: () => SheetTools;
      run: (operation: () => Promise<void>) => Promise<void>;
      apply: (reply: Reply) => Promise<void>;
    },
  ) {
    document.addEventListener('pointerdown', (event) => {
      const target = event.target as HTMLElement;
      const surface = target.closest<HTMLElement>('[data-focus]');
      if (surface && !target.matches('input,textarea,[contenteditable="true"]'))
        this.focus = surface.dataset.focus ?? this.focus;
    });
    document.addEventListener('focusin', (event) => {
      const target = event.target as HTMLElement;
      this.focus = target.matches('input,textarea,[contenteditable="true"]')
        ? 'text'
        : (target.closest<HTMLElement>('[data-focus]')?.dataset.focus ?? this.focus);
    });
    document.addEventListener('compositionstart', () => {
      this.composing = true;
      this.owner.controls();
    });
    document.addEventListener('compositionend', () => {
      this.composing = false;
      this.owner.controls();
    });
    document.addEventListener('keydown', (event) => {
      const target = event.target as HTMLElement;
      if (
        !this.owner.snapshot() ||
        this.owner.blocked() ||
        this.composing ||
        event.isComposing ||
        target.matches('input,textarea,select,button,[contenteditable="true"]') ||
        (target.matches('summary') && ['Enter', ' ', 'Tab'].includes(event.key))
      )
        return;
      if (this.owner.template().gestureActive) {
        event.preventDefault();
        if (!this.owner.template().gestureKey(event) && event.key === 'Escape')
          void this.owner.template().cancelGesture();
        return;
      }
      if (event.key === 'Escape' && this.owner.drawing.cancelGesture()) {
        event.preventDefault();
        return;
      }
      if (
        event.key === 'Escape' &&
        !this.pendingSequence &&
        this.owner.drawing.clearRouteSection()
      ) {
        event.preventDefault();
        return;
      }
      if (this.owner.tools().key(event)) return;
      const primary = navigator.platform.toLowerCase().includes('mac')
        ? event.metaKey
        : event.ctrlKey;
      const key = event.key.toLowerCase();
      const relevant =
        this.pendingSequence ||
        event.key.length === 1 ||
        ['escape', 'delete', 'backspace'].includes(key);
      if (!relevant) return;
      if (
        this.pendingSequence ||
        (primary && ['s', 'z', 'o', 'p', 'k'].includes(key)) ||
        (!event.ctrlKey &&
          !event.metaKey &&
          !event.altKey &&
          ['e', 'f', 'w', 't', 'p', 'm', 'r', 'escape', 'delete', 'backspace'].includes(key))
      )
        event.preventDefault();
      const captured = this.owner.context();
      void this.owner.run(async () => {
        const reply = await send({
          type: 'key',
          context: captured,
          key: event.key,
          control: event.ctrlKey,
          meta: event.metaKey,
          alt: event.altKey,
          shift: event.shiftKey,
          repeat: event.repeat,
          composing: event.isComposing,
          input: inputId(),
          now_ms: Math.floor(performance.now()),
        });
        this.pendingSequence = reply.request === 'key_prefix';
        await this.owner.apply(reply);
      });
    });
    document.addEventListener('keyup', (event) => {
      if (event.key === 'Alt') this.owner.tools().releaseAlt();
    });
    window.addEventListener('blur', () => this.owner.tools().releaseAlt());
  }
}
