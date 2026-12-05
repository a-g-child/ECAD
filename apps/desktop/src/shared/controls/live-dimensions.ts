/** Live dimension locks for two-point artwork. Empty fields return an axis to the pointer. */
import { formatLength, lengthUnit, parseLength, unitLabel } from './dimensions';
import { element, icon } from './ui';

export type DimensionShape = 'line' | 'rectangle' | 'circle' | 'polygon' | 'ellipse';
export type DimensionLocks = [string | null, string | null];
export class LiveDimensions {
  private root = element('div', 'live-dimensions');
  private unit = lengthUnit();
  private refreshLock = new Map<HTMLInputElement, () => void>();
  private fields: HTMLInputElement[];
  private field(name: string, angle: boolean) {
    const units = angle ? '°' : unitLabel();
    const field = element('input', 'property-input');
    field.setAttribute('aria-label', name + ' (' + units + ')');
    field.inputMode = 'decimal';
    field.title = 'Type to lock this dimension. Clear to follow the pointer.';
    const label = element('label');
    label.append(name, field, units);
    const lock = element('button', 'command-button');
    lock.type = 'button';
    lock.setAttribute('aria-label', 'Lock ' + name.toLowerCase());
    const paint = () => {
      const locked = !!field.value.trim();
      lock.setAttribute('aria-pressed', String(locked));
      lock.title = (locked ? 'Release ' : 'Lock ') + name.toLowerCase();
      lock.replaceChildren(icon(locked ? 'lock' : 'unlock'));
      field.toggleAttribute('data-locked', locked);
    };
    this.refreshLock.set(field, paint);
    const update = () => {
      if (this.shape === 'circle' && field.value.trim()) {
        const other = this.fields.find((input) => input !== field);
        if (other?.value) {
          other.value = '';
          delete other.dataset.exact;
          this.refreshLock.get(other)?.();
        }
      }
      paint();
      this.changed();
    };
    lock.onclick = () => {
      if (field.value.trim()) {
        field.value = '';
        delete field.dataset.exact;
      } else {
        field.dataset.exact = field.dataset.measured;
        field.value = field.placeholder;
      }
      update();
      field.focus();
    };
    paint();
    this.root.append(label, lock);
    field.onfocus = () => field.select();
    field.oninput = () => {
      delete field.dataset.exact;
      update();
    };
    return field;
  }
  constructor(
    private surface: SVGSVGElement,
    event: PointerEvent,
    private shape: DimensionShape,
    private changed: () => void,
    private confirm: () => void,
    private cancel: () => void,
    private parameter?: HTMLSelectElement,
  ) {
    const polar = shape === 'line' || shape === 'polygon';
    if (this.parameter) {
      this.root.append(this.parameter);
      this.parameter.addEventListener('change', this.changed);
    }
    this.fields = [
      this.field(
        shape === 'line'
          ? 'Length'
          : shape === 'rectangle' || shape === 'ellipse'
            ? 'Width'
            : 'Radius',
        false,
      ),
      this.field(polar ? 'Angle' : shape === 'circle' ? 'Diameter' : 'Height', polar),
    ];
    this.root.setAttribute('role', 'group');
    this.root.setAttribute('aria-label', shape[0].toUpperCase() + shape.slice(1) + ' dimensions');
    surface.after(this.root);
    const box = this.root.getBoundingClientRect();
    this.root.style.left =
      Math.max(0, Math.min(event.clientX + 18, innerWidth - box.width - 4)) + 'px';
    // Keep the fields clear of short segments drawn around the first point.
    const top = event.clientY - box.height - 56;
    this.root.style.top =
      Math.max(0, Math.min(top >= 4 ? top : event.clientY + 56, innerHeight - box.height - 4)) +
      'px';
    this.root.addEventListener('keydown', this.key);
    surface.addEventListener('keydown', this.key, true);
  }
  show(delta: readonly string[]) {
    const polar = this.shape === 'line' || this.shape === 'polygon';
    let measured = delta;
    if (this.shape !== 'rectangle' && this.shape !== 'ellipse') {
      const [dx, dy] = delta.map(Number);
      const distance = Math.round(Math.hypot(dx, dy));
      if (polar) {
        measured = [String(distance), String((Math.atan2(-dy, dx) * 180) / Math.PI)];
      } else {
        const radius = BigInt(this.offsets()?.[0] ?? distance);
        measured = [String(radius), String(2n * radius)];
      }
    }
    this.fields.forEach((field, i) => {
      if (!field.hasAttribute('data-locked')) {
        field.dataset.measured = measured[i];
        field.placeholder =
          polar && i === 1
            ? String(Number(Number(measured[i]).toFixed(3)))
            : formatLength(measured[i], this.unit);
      }
    });
  }
  offsets(): DimensionLocks | undefined {
    const result: DimensionLocks = [null, null];
    let valid = true;
    this.fields.forEach((field, i) => {
      try {
        if (field.value.trim()) {
          if ((this.shape === 'line' || this.shape === 'polygon') && i === 1) {
            const degrees = (field.dataset.exact ?? field.value).trim();
            if (
              (!field.dataset.exact && !/^[+-]?(?:\d+(?:\.\d*)?|\.\d+)$/.test(degrees)) ||
              !Number.isFinite(Number(degrees))
            )
              throw new Error('Enter an angle in degrees.');
            result[i] = degrees;
          } else {
            const length = field.dataset.exact ?? parseLength(field.value, this.unit);
            if (
              this.shape !== 'rectangle' &&
              this.shape !== 'ellipse' &&
              (BigInt(length) <= 0n || !Number.isSafeInteger(Number(length)))
            )
              throw new Error('Enter a positive length within range.');
            if (length === '0') throw new Error('Enter a nonzero dimension.');
            if (this.shape === 'circle') {
              const value = BigInt(length);
              if (i === 1 && value % 2n)
                throw new Error('Diameter must give a whole micrometre radius.');
              result[0] = String(i === 1 ? value / 2n : value);
              result[1] = '0'; // Exact rim point due east of the accepted centre.
            } else result[i] = length;
          }
        }
        field.removeAttribute('aria-invalid');
        field.title = 'Type to lock this dimension. Clear to follow the pointer.';
      } catch (error) {
        field.title = (error as Error).message;
        field.setAttribute('aria-invalid', 'true');
        valid = false;
      }
    });
    return valid ? result : undefined;
  }
  private key = (event: KeyboardEvent) => {
    if (event.isComposing || event.ctrlKey || event.metaKey || event.altKey) return;
    const index = this.fields.indexOf(event.target as HTMLInputElement);
    if ((event.target as Element).closest('button') && event.key !== 'Escape') return;
    if (event.key === 'Tab') {
      const controls = this.parameter ? [...this.fields, this.parameter] : this.fields;
      const current = controls.findIndex((control) => control === event.target);
      const next =
        current < 0
          ? event.shiftKey
            ? controls.length - 1
            : 0
          : (current + (event.shiftKey ? -1 : 1) + controls.length) % controls.length;
      controls[next].focus();
    } else if (this.parameter && event.target === this.parameter && event.key !== 'Escape') return;
    else if (event.key === 'Escape') this.cancel();
    else if (event.key === 'Enter') {
      if (!event.repeat) this.confirm();
    } else if (index === -1 && /^[0-9.+-]$/.test(event.key)) {
      const field = this.fields[0];
      field.focus();
      field.value = event.key;
      field.dispatchEvent(new Event('input'));
    } else return;
    event.preventDefault();
    event.stopPropagation();
  };
  close() {
    if (this.root.contains(document.activeElement)) this.surface.focus();
    this.surface.removeEventListener('keydown', this.key, true);
    if (this.parameter) {
      this.parameter.removeEventListener('change', this.changed);
    }
    this.root.remove();
  }
}
