/** Footer grid toggle with pointer long-press and equivalent keyboard/context-menu settings access. */
import { element } from '../shared/controls/ui';
import { segmentedChoice } from '../shared/controls/segmented-choice';
import {
  dimension,
  readDimension,
  writeDimension,
  formatLength,
  unitLabel,
} from '../shared/controls/dimensions';
import {
  activeGridContext,
  type EditorGridContext,
  drawingGrid,
  observeDrawingGrid,
  setDrawingGrid,
  validGridSpacing,
} from '../shared/drawing/grid';
export class GridControl {
  readonly button = element('button', 'status-cell grid-toggle', 'Grid');
  private dialog = element('dialog', 'settings-dialog grid-settings compact-dialog');
  private spacing = element('input');
  private visible = element('input');
  private snap = element('input');
  private majorIntensity = element('input');
  private minorIntensity = element('input');
  private style = segmentedChoice('Grid appearance', [
    { value: 'dots', label: 'Dots' },
    { value: 'lines', label: 'Lines' },
  ] as const);
  private context: EditorGridContext | null = null;
  private heading = element('h3');
  private error = element('p', 'settings-error');
  private timer: ReturnType<typeof setTimeout> | null = null;
  private held = false;
  private start: [number, number] | null = null;
  constructor(private action: (id: string) => void) {
    this.button.dataset.action = 'drawing.grid.toggle';
    this.button.setAttribute('aria-label', 'Toggle drawing grid');
    this.button.dataset.controlHelp =
      'Hold for settings · Right-click or Shift+F10 also opens settings';
    this.button.setAttribute('aria-haspopup', 'dialog');
    this.button.setAttribute('aria-controls', 'drawing-grid-settings');
    this.dialog.id = 'drawing-grid-settings';
    this.dialog.setAttribute('aria-label', 'Drawing grid settings');
    this.dialog.dataset.focus = 'workspace';
    this.error.setAttribute('role', 'alert');
    this.visible.type = this.snap.type = 'checkbox';
    for (const slider of [this.majorIntensity, this.minorIntensity]) {
      slider.type = 'range';
      slider.min = '0';
      slider.max = '100';
    }
    dimension(this.spacing, 'Grid spacing (µm)');
    const field = (label: string, input: HTMLElement) => {
      const row = element(input instanceof HTMLInputElement ? 'label' : 'div', 'grid-setting');
      row.append(element('span', '', label), input);
      return row;
    };
    const apply = element('button', 'primary', 'Apply grid settings');
    const cancel = element('button', 'plain', 'Cancel');
    apply.addEventListener('click', () => {
      const spacing = readDimension(this.spacing);
      if (!validGridSpacing(spacing)) {
        this.error.textContent = `Enter spacing between ${formatLength('1')} and ${formatLength('4294967295')} ${unitLabel()}.`;
        this.spacing.focus();
        return;
      }
      setDrawingGrid(
        {
          visible: this.visible.checked,
          snap: this.snap.checked,
          spacing,
          majorIntensity: this.majorIntensity.valueAsNumber,
          minorIntensity: this.minorIntensity.valueAsNumber,
          style: this.style.value as 'dots' | 'lines',
        },
        this.context!,
      );
      this.close();
    });
    cancel.addEventListener('click', () => this.close());
    this.dialog.addEventListener('cancel', (event) => {
      event.preventDefault();
      this.close();
    });
    const header = element('header', 'settings-header');
    header.append(this.heading);
    const body = element('div', 'settings-form');
    body.append(
      field('Show grid', this.visible),
      field('Snap to grid', this.snap),
      field('Spacing', this.spacing),
      field('Appearance', this.style.root),
      field('Major intensity', this.majorIntensity),
      field('Minor intensity', this.minorIntensity),
      element(
        'p',
        'hint',
        'Spacing uses drawing coordinates. Dense grids show fewer lines as you zoom out. Numeric input and Alt bypass grid snapping.',
      ),
      this.error,
    );
    const footer = element('footer', 'settings-footer');
    footer.append(cancel, apply);
    this.dialog.append(header, body, footer);
    document.body.append(this.dialog);
    this.button.addEventListener('pointerdown', (event) => {
      if (event.button !== 0 || this.button.disabled) return;
      this.held = false;
      this.start = [event.clientX, event.clientY];
      this.timer = setTimeout(() => {
        this.timer = null;
        this.held = true;
        this.start = null;
        this.action('drawing.grid.settings');
      }, 500);
    });
    const stop = () => {
      if (this.timer !== null) clearTimeout(this.timer);
      this.timer = null;
      this.start = null;
    };
    window.addEventListener('pointerup', stop);
    window.addEventListener('pointercancel', stop);
    window.addEventListener('blur', stop);
    this.button.addEventListener('pointerleave', stop);
    this.button.addEventListener('pointermove', (event) => {
      if (
        this.start &&
        Math.hypot(event.clientX - this.start[0], event.clientY - this.start[1]) > 6
      )
        stop();
    });
    // The shell dispatches short clicks through the action registry. Suppress only the held click.
    this.button.addEventListener(
      'click',
      (event) => {
        if (this.held) {
          event.preventDefault();
          event.stopImmediatePropagation();
          this.held = false;
        }
      },
      true,
    );
    this.button.addEventListener('click', () => this.action('drawing.grid.toggle'));
    this.button.addEventListener('contextmenu', (event) => {
      event.preventDefault();
      stop();
      this.held = false;
      this.action('drawing.grid.settings');
    });
    this.button.addEventListener('keydown', (event) => {
      if (event.key === 'F10' && event.shiftKey) {
        event.preventDefault();
        this.action('drawing.grid.settings');
      }
    });
    observeDrawingGrid(() => this.refresh());
    this.refresh();
  }
  refresh() {
    const p = drawingGrid();
    this.button.textContent = `Grid ${p.visible ? 'On' : 'Off'}`;
    this.button.setAttribute('aria-pressed', String(p.visible));
    this.button.setAttribute(
      'aria-description',
      `Grid spacing ${formatLength(p.spacing)} ${unitLabel()}. Hold, right-click or press Shift+F10 for settings.`,
    );
  }
  toggle() {
    const p = drawingGrid();
    setDrawingGrid({ ...p, visible: !p.visible });
  }
  open() {
    this.context = activeGridContext();
    this.heading.textContent = `${this.context.label} grid settings`;
    const p = drawingGrid(this.context);
    this.visible.checked = p.visible;
    this.snap.checked = p.snap;
    this.style.value = p.style;
    this.majorIntensity.valueAsNumber = p.majorIntensity;
    this.minorIntensity.valueAsNumber = p.minorIntensity;
    writeDimension(this.spacing, p.spacing);
    this.error.textContent = '';
    this.dialog.showModal();
    this.spacing.focus();
  }
  private close() {
    this.held = false;
    this.dialog.close();
    this.button.focus({ preventScroll: true });
  }
}
