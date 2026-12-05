/** Exact path property controls shared by drafting workspaces. */
import type { VertexSelection } from '../drawing/vertex-selection';
import {
  chamferRectangle,
  cornerBounds,
  rectangleBounds,
  type ExactPoint,
} from '../drawing/rectangle';
import { readDimension, writeDimension } from './dimensions';
import { lengthSpinBox } from './numeric-spin-box';
import { commandButton, element } from './ui';

function coordinate(
  host: HTMLElement,
  caption: string,
  name: string,
  initial: string,
  positive = false,
) {
  const input = element('input', 'property-input');
  input.value = initial;
  const control = lengthSpinBox(input, name + ' (µm)', {
    step: 100n,
    precision: 3,
    minimum: positive ? 1n : undefined,
  });
  const row = element('div', 'property-row');
  row.append(element('span', 'property-label', caption), control);
  host.append(row);
  const read = () => {
    const text = readDimension(input);
    if (!/^[+-]?\d+$/.test(text) || (positive && BigInt(text) <= 0n))
      throw new Error(
        'Enter a valid ' + name.toLowerCase() + (positive ? ' greater than zero.' : '.'),
      );
    return BigInt(text);
  };
  return { input, read };
}

export function pathGeometry(points: ExactPoint[], selection: VertexSelection) {
  if (points.length !== 2 && !rectangleBounds(points)) return vertexGeometry(points, selection);
  let editor = dimensionalGeometry(points);
  const root = element('div');
  const title = editor.title;
  function showVertices(vertices: ExactPoint[]) {
    selection.tableOpen = true;
    editor = vertexGeometry(vertices, selection);
    const dimensions = commandButton('Edit dimensions', 'properties', 'Edit dimensions');
    dimensions.onclick = () => {
      const current = editor.read();
      if (dimensions.disabled) return;
      selection.inspect(selection.owner);
      selection.tableOpen = false;
      selection.highlight(null);
      editor = dimensionalGeometry(current);
      root.replaceChildren(editor.root, toggle);
      editor.root.querySelector('input')?.focus();
    };
    function availability() {
      const current = editor.read();
      dimensions.disabled =
        !current.every((p) => p.every((v) => /^[+-]?\d+$/.test(v))) ||
        (current.length !== 2 && !rectangleBounds(current));
    }
    editor.root.addEventListener('input', availability);
    root.replaceChildren(editor.root, dimensions);
  }
  const toggle = commandButton('Edit individual vertices', 'path', 'Edit vertices');
  toggle.onclick = () => {
    try {
      showVertices(editor.read());
      editor.root.querySelector('input')?.focus();
    } catch {
      root.querySelector<HTMLInputElement>('input[aria-invalid="true"]')?.focus();
    }
  };
  if (selection.tableOpen) showVertices(points);
  else root.append(editor.root, toggle);
  return { root, title, read: () => editor.read() };
}

function dimensionalGeometry(points: ExactPoint[]) {
  const bounds = rectangleBounds(points);
  if (bounds) return boundsGeometry('Rectangle', points, bounds);
  return lineGeometry(geometryRoot(), points);
}

function geometryRoot() {
  const root = element('div', 'path-geometry');
  root.dataset.propertyComposite = 'geometry';
  return root;
}

export function arcGeometry(points: ExactPoint[]) {
  const root = geometryRoot();
  const controls = points.map(([x, y], i) => {
    const name = ['Start', 'Radius point', 'End'][i];
    return [
      coordinate(root, name + ' X', name + ' X', x),
      coordinate(root, name + ' Y', name + ' Y', y),
    ];
  });
  return {
    root,
    title: 'Circular arc',
    read: (): ExactPoint[] => controls.map(([x, y]) => [String(x.read()), String(y.read())]),
  };
}

export function ellipseGeometry(a: ExactPoint, b: ExactPoint) {
  return boundsGeometry('Ellipse', [a, b], cornerBounds(a, b));
}

function boundsGeometry(
  title: string,
  points: ExactPoint[],
  bounds: ReturnType<typeof cornerBounds>,
) {
  const root = geometryRoot();
  const x = coordinate(root, 'X', title + ' X', String(bounds.w));
  const y = coordinate(root, 'Y', title + ' Y', String(bounds.n));
  const width = coordinate(root, 'Width', title + ' width', String(bounds.e - bounds.w), true);
  const height = coordinate(root, 'Height', title + ' height', String(bounds.s - bounds.n), true);
  root.title = 'X and Y locate the top-left corner. Width and height extend from that corner.';
  const diameter = bounds.e - bounds.w;
  if (title === 'Ellipse' && diameter === bounds.s - bounds.n && diameter % 2n === 0n) {
    const radius = coordinate(root, 'Radius', 'Circle radius', String(diameter / 2n), true);
    radius.input.title = 'Resize around the centre';

    radius.input.addEventListener('input', () => {
      try {
        const r = radius.read();
        const centreX = x.read() + width.read() / 2n;
        const centreY = y.read() + height.read() / 2n;
        writeDimension(x.input, String(centreX - r));
        writeDimension(y.input, String(centreY - r));
        writeDimension(width.input, String(2n * r));
        writeDimension(height.input, String(2n * r));
      } catch {
        // Keep the invalid draft visible for correction before applying.
      }
    });
    for (const field of [width, height])
      field.input.addEventListener('input', () => {
        try {
          const w = width.read();
          radius.input.disabled = w !== height.read() || w % 2n !== 0n;
          writeDimension(radius.input, radius.input.disabled ? '' : String(w / 2n));
        } catch {
          radius.input.disabled = true;
        }
      });
    return {
      title,
      root,
      read: () => {
        if (!radius.input.disabled) radius.read();
        return read();
      },
    };
  }
  if (title === 'Rectangle') {
    const setback = coordinate(root, 'Chamfer setback', 'Rectangle chamfer setback', '0');
    setback.input.dataset.rectangleTool = 'chamfer';
    setback.input.title =
      'Distance along each side. Applying a chamfer creates an editable eight-sided path.';
    return { title, root, read: () => chamferRectangle(read(), setback.read()) };
  }
  return { title, root, read };
  function read() {
    const left = x.read(),
      top = y.read();
    const right = left + width.read(),
      bottom = top + height.read();
    return points.map(([u, v]): ExactPoint => [
      String(BigInt(u) === bounds.w ? left : right),
      String(BigInt(v) === bounds.n ? top : bottom),
    ]);
  }
}

function lineGeometry(root: HTMLElement, points: ExactPoint[]) {
  const ends = points.map(([x, y], i) => {
    const end = i ? 'End' : 'Start';
    return [
      coordinate(root, end + ' X', end + ' X', x),
      coordinate(root, end + ' Y', end + ' Y', y),
    ];
  });
  const length = coordinate(root, 'Length', 'Line length', '1', true);
  const angle = element('input', 'property-input');
  angle.type = 'number';
  angle.step = 'any';
  angle.setAttribute('aria-label', 'Line angle (°)');
  const row = element('label', 'property-row');
  row.append(element('span', 'property-label', 'Angle (°)'), angle);
  root.append(row);
  row.title =
    'Measured counterclockwise from the right. Length and angle keep the start point fixed.';

  // Keep the original vector precision when only one polar component changes.
  let magnitude = 0;
  let bearing = 0;
  let measuredLength = '';
  let measuredAngle = '';
  let valid = true;
  function measure() {
    const dx = Number(ends[1][0].read() - ends[0][0].read());
    const dy = Number(ends[1][1].read() - ends[0][1].read());
    magnitude = Math.hypot(dx, dy);
    bearing = Math.atan2(-dy, dx);
    const editable = Number.isSafeInteger(Math.round(magnitude));
    length.input.disabled = angle.disabled = !editable;
    writeDimension(length.input, editable ? String(Math.round(magnitude)) : '');
    measuredAngle = editable ? String(Number(((bearing * 180) / Math.PI).toFixed(3))) : '';
    measuredLength = readDimension(length.input);
    angle.value = measuredAngle;
  }
  measure();
  root.addEventListener('input', (event) => {
    valid = false;
    try {
      if (event.target === length.input || event.target === angle) {
        const ticks = Number(length.read());
        if (!Number.isSafeInteger(ticks) || !Number.isFinite(angle.valueAsNumber)) return;
        const distance = readDimension(length.input) === measuredLength ? magnitude : ticks;
        const radians =
          angle.value === measuredAngle ? bearing : ((angle.valueAsNumber % 360) * Math.PI) / 180;
        const delta = [Math.cos(radians), -Math.sin(radians)];
        ends[1].forEach((field, axis) => {
          const offset = BigInt(Math.round(distance * delta[axis]));
          writeDimension(field.input, String(ends[0][axis].read() + offset));
        });
      } else {
        measure();
      }
      valid = true;
    } catch {
      // An unfinished coordinate or dimension remains editable in the draft.
    }
  });
  return {
    title: 'Line',
    root,
    read: () => {
      if (!valid || ends[0].every((field, axis) => field.read() === ends[1][axis].read()))
        throw new Error('Enter a valid line length, angle and endpoints.');
      return ends.map(([x, y]): ExactPoint => [String(x.read()), String(y.read())]);
    },
  };
}

/** Keep a repeated closing point out of the table and restore it only at the path boundary. */
function vertexGeometry(points: ExactPoint[], selection: VertexSelection) {
  const root = element('div', 'path-geometry');
  root.dataset.propertyComposite = 'vertices';
  const table = element('table', 'vertex-table');
  const head = table.createTHead().insertRow();
  for (const title of ['Vertex', 'X', 'Y']) head.append(element('th', '', title));
  const body = table.createTBody();
  const closed = points[0].every((v, i) => v === points.at(-1)![i]);
  const closure = element('input');
  closure.type = 'checkbox';
  closure.checked = closed;
  const label = element('label');
  label.append(closure, ' Closed path');
  const controls = element('div', 'settings-actions');
  const add = element('button', 'plain', 'Insert vertex'),
    remove = element('button', 'plain', 'Remove vertex'),
    reverse = element('button', 'plain', 'Reverse');
  for (const button of [add, remove, reverse]) button.type = 'button';
  controls.append(add, remove, reverse);
  root.append(table, label, controls);
  const original = closed ? points.slice(0, -1) : points;
  const sources: (number | null)[] = original.map((_, i) => i);
  let active = Math.min(selection.index ?? 0, original.length - 1);
  let inputs: HTMLInputElement[][] = [];
  const readRows = () => inputs.map(([x, y]): ExactPoint => [readDimension(x), readDimension(y)]);
  const select = (index: number) => {
    active = index;
    selection.highlight(sources[index]);
    Array.from(body.rows).forEach((row, i) => row.classList.toggle('active-vertex', i === index));
    remove.disabled = inputs.length <= (closure.checked ? 3 : 2);
  };
  function paint(vertices: ExactPoint[]) {
    body.replaceChildren();
    inputs = vertices.map(([x, y], i) => {
      const row = body.insertRow();
      row.append(element('th', '', String(i + 1)));
      row.addEventListener('focusin', () => select(i));
      row.onclick = () => select(i);
      return [x, y].map((value, axis) => {
        const input = element('input', 'property-input');
        input.value = value;
        row.insertCell().append(
          lengthSpinBox(input, 'Vertex ' + (i + 1) + (axis ? ' Y' : ' X') + ' (µm)', {
            step: 100n,
            precision: 3,
          }),
        );
        return input;
      });
    });
    select(Math.min(active, vertices.length - 1));
  }
  function change(vertices: ExactPoint[]) {
    paint(vertices);
    root.dispatchEvent(new Event('input', { bubbles: true }));
    inputs[active][0].focus();
  }
  add.onclick = () => {
    const vertices = readRows();
    if (vertices.some((p) => p.some((v) => !/^[-+]?\d+$/.test(v)))) return;
    const a = vertices[active],
      b = vertices[active + 1] ?? (closure.checked ? vertices[0] : null);
    const p = a.map((v, i) =>
      String(
        b ? (BigInt(v) + BigInt(b[i])) / 2n : 2n * BigInt(v) - BigInt(vertices[active - 1][i]),
      ),
    ) as ExactPoint;
    vertices.splice(++active, 0, p);
    sources.splice(active, 0, null);
    change(vertices);
  };
  remove.onclick = () => {
    const vertices = readRows();
    vertices.splice(active, 1);
    sources.splice(active, 1);
    change(vertices);
  };
  reverse.onclick = () => {
    const vertices = readRows();
    active = vertices.length - 1 - active;
    sources.reverse();
    change(vertices.reverse());
  };
  closure.oninput = () => select(active);
  selection.selectRow = (index) => {
    const row = sources.indexOf(index);
    if (row < 0) return;
    select(row);
    body.rows[row].scrollIntoView({ block: 'nearest' });
  };
  paint(original);
  return {
    title: 'Polyline',
    root,
    read: () => {
      const vertices = readRows();
      return closure.checked ? [...vertices, vertices[0]] : vertices;
    },
  };
}
