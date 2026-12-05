import { rectangleCorners } from '../../shared/controls/rectangle-corners';
import { physicalColours } from '../../shared/controls/physical-colours';
import { controlHelp } from '../../shared/controls/control-help';
/** Sheet union inspection uses shared sections and field policy without changing property ownership. */
import {
  dimension,
  dimensionPoints,
  dimensionSummary,
  readDimension,
  formatLength,
  formatCoordinates,
  unitName,
  unitPresentation,
} from '../../shared/controls/dimensions';
import type { Context, PropertyRow, SceneRow } from '../../bridge/types';
import { element } from '../../shared/controls/ui';
import { schematicFonts } from './schematic-font-properties';
import { appearanceControl } from '../../shared/controls/appearance-controls';
import type { Shell } from '../../workspace/shell';
import { PropertySections } from '../../shared/controls/property-sections';
import { PropertyCompletion } from '../../shared/controls/property-completion';
import { TextContentEditor } from '../../shared/text/text-content';
import type { SheetPropertyDraft } from './sheet-property-draft';
import { PictureFields } from '../../shared/controls/picture-controls';
import { textPosition } from './text-position';
import { keyOf } from '../../bridge/types';
import { vertexSelection } from '../../shared/drawing/vertex-selection';
import { arcGeometry, ellipseGeometry, pathGeometry } from '../../shared/controls/path-geometry';
export class SheetProperties {
  readonly sections = new PropertySections();
  private contextKey = '';
  private lastField: HTMLElement | undefined;
  constructor(
    private shell: Shell,
    private draft: SheetPropertyDraft,
    private previewHeight: (height: string | null) => void,
  ) {
    shell.inspector.classList.add('sheet-inspector');
    shell.inspector.addEventListener('input', (event) => {
      this.lastField = event.target as HTMLElement;
    });
    new PropertyCompletion(
      shell.inspector,
      () => !draft.recovery,
      () => draft.pending,
      () => draft.working || draft.importing,
      () => draft.complete(),
      () => draft.revert(),
      { enterFocus: () => shell.canvas.focus() },
    );
  }
  async prepareSwitch() {
    const okay = await this.draft.complete();
    if (!okay)
      this.sections.focus(
        this.lastField?.isConnected
          ? this.lastField
          : (this.shell.inspector.querySelector<HTMLElement>('button,input,textarea') ?? undefined),
      );
    return okay;
  }
  /** Object actions share the same group as the union-inspected identities/references. */
  objectActions() {
    return this.shell.inspector.querySelector<HTMLElement>(
      '[data-section="sheet-object"] .property-section-body,[data-section="sheet-advanced"] .property-section-body',
    )!;
  }
  render(
    contextKey: string,
    rows: PropertyRow[],
    count: number,
    captured: Context,
    picture?: SceneRow,
  ) {
    const shell = this.shell;
    if (this.draft.pending && !this.draft.recovery) return false;
    this.draft.bind(captured);
    rows = rows.filter((row) => row.key !== 'identity');
    shell.inspector.dataset.inspectedObject =
      captured.selection.length === 1 ? keyOf(captured.selection[0]) : '';
    const scroll = contextKey === this.contextKey ? shell.inspector.scrollTop : 0;
    this.contextKey = contextKey;
    const path =
      count === 1 && captured.selection[0]?.kind === 'polyline' ? captured.selection[0] : null;
    const vertices = vertexSelection(shell.svg).inspect(path ? keyOf(path) : undefined);
    shell.inspector.replaceChildren();
    shell.inspectorCount.textContent = count ? `${count} SELECTED` : 'NO SELECTION';
    const textOnly =
      count > 0 &&
      captured.selection.every((target) => target.kind === 'label') &&
      rows.some((row) => row.key === 'drawing_text');
    shell.inspector.classList.toggle('text-inspector', textOnly);
    shell.surfaces.inspectorTitle('sheet', textOnly ? 'Text properties' : 'Properties');
    if (!count) {
      const note = element('div', 'inspector-empty');
      note.append(
        element('strong', '', 'Inspect your design'),
        element(
          'p',
          '',
          'Select an object in the drawing or project tree. Shift-select to inspect and edit shared properties.',
        ),
      );
      shell.inspector.append(note);
      return;
    }
    if (!textOnly)
      shell.inspector.append(
        dimensionSummary([], `${rows.length} properties · lengths in`, 'inspector-summary'),
      );
    const groups = new Map<string, HTMLElement>();
    const groupFor = (id: string, title: string) => {
      let body = groups.get(id);
      if (!body) {
        const section = this.sections.section(
          `sheet-${id === 'object' && textOnly ? 'advanced' : id}`,
          title,
          !(textOnly && id === 'object'),
        );
        shell.inspector.append(section.root);
        groups.set(id, section.body);
        body = section.body;
      }
      return body;
    };
    if (this.draft.recovery) {
      const note = element(
        'p',
        'inspector-note',
        'A sheet properties edit was interrupted. Revert its fields before continuing.',
      );
      const revert = element('button', 'plain', 'Revert pending sheet fields');
      revert.addEventListener('click', () => void this.draft.revert());
      shell.inspector.append(note, revert);
      return;
    }
    const finish = () =>
      void this.draft.complete().then((okay) => {
        if (okay) shell.canvas.focus();
      });
    const fonts = schematicFonts(
      rows,
      (changes) => {
        this.draft.stage(changes);
        if (textOnly && 'text_height' in changes) this.previewHeight(changes.text_height);
      },
      finish,
    );
    const category = (key: string) =>
      key === 'drawing_text'
        ? 'content'
        : ['drawing_position', 'drawing_vertices', 'route_mode'].includes(key)
          ? 'geometry'
          : [
                'font_family',
                'text_height',
                'text_bold',
                'text_italic',
                'text_horizontal',
                'text_vertical',
                'stroke_width',
                'line_pattern',
                'drawing_colour',
                'symbol_text_colour',
                'drawing_style',
              ].includes(key)
            ? 'appearance'
            : 'object';
    const titles = {
      content: 'Content',
      appearance: 'Appearance',
      geometry: 'Geometry',
      object: textOnly ? 'Advanced properties' : 'Object',
    };
    for (const [id, title] of Object.entries(titles)) {
      if (rows.some((row) => category(row.key) === id)) groupFor(id, title);
    }
    if (fonts) groupFor('appearance', 'Appearance').append(fonts.root);
    for (const row of rows) {
      if (row.artwork_vertices && row.key === 'drawing_vertices') {
        const editor = row.arc
          ? arcGeometry(row.artwork_vertices)
          : row.ellipse
            ? ellipseGeometry(row.artwork_vertices[0], row.artwork_vertices[1])
            : pathGeometry(row.artwork_vertices, vertices);
        const corners = row.ellipse
          ? null
          : rectangleCorners(row.artwork_vertices, row.corner_radii);
        const geometry = element('div');
        if (row.sampled_fillet) {
          const convert = element('button', 'plain', 'Convert to circular arc');
          convert.onclick = () => {
            this.draft.stage({ convert_fillet: 'arc' });
            finish();
          };
          geometry.append(convert);
        }
        geometry.append(editor.root);
        if (corners) geometry.append(corners.root);
        geometry.addEventListener('input', () => {
          let value: string | null = null;
          let radii: string | null = null;
          try {
            const outline = editor.read();
            radii = JSON.stringify(corners?.read(outline) ?? null);
            value = JSON.stringify(outline);
          } catch {
            /* Retain invalid input for correction. */
          }
          this.draft.stage({
            artwork_vertices: value,
            ...(corners ? { corner_radii: radii } : {}),
          });
        });
        groupFor('geometry', 'Geometry').append(geometry);
        continue;
      }
      if (fonts?.keys.includes(row.key)) continue;
      if (textOnly && row.key === 'drawing_position' && row.editable) {
        groupFor('geometry', 'Geometry').append(
          textPosition(row, (key, value) => this.draft.stage({ [key]: value })),
        );
        continue;
      }
      const group = element('div', 'property-row');
      group.dataset.property = row.key;
      const label = element('label', 'property-label');
      const caption = unitPresentation(element('span', '', row.label), (node) => {
        node.textContent = unitName(row.label);
      });
      label.append(caption);
      group.dataset.scope = row.scope;
      unitPresentation(label, (node) => {
        node.title = `${row.scope}\n${unitName(row.label)}\n${row.applicable} applicable · ${row.unsupported} unsupported · ${row.restricted} restricted${row.origin ? '\nSource: ' + row.origin : ''}`;
      });
      if (row.applicable < count)
        label.append(element('span', 'property-count', `${row.applicable}/${count}`));
      if (!textOnly) label.append(element('span', 'property-scope', row.scope));
      if (row.editable && row.choices?.length) {
        const select = element('select', 'property-input');
        select.id = 'property-' + row.key;
        select.setAttribute('aria-label', row.label);
        label.htmlFor = select.id;
        if (row.mixed) {
          const mixed = element('option', '', 'Mixed');
          mixed.value = '';
          mixed.disabled = true;
          select.append(mixed);
        }
        for (const [id, name] of row.choices) {
          const option = element('option', '', name);
          option.value = id;
          select.append(option);
        }
        if (row.key === 'line_pattern') {
          const reset = element('option', '', 'Use default');
          reset.value = '__inherit';
          select.append(reset);
        }
        select.value = row.value ?? '';
        select.onchange = () =>
          this.draft.stage({ [row.key]: select.value === '__inherit' ? null : select.value });
        group.append(label, select);
      } else if (row.editable && row.kind === 'physical_colours') {
        const colours = physicalColours(row.value, row.mixed, (value) =>
          this.draft.stage({ [row.key]: value }),
        );
        colours.first.id = `property-${row.key}`;
        label.htmlFor = colours.first.id;
        group.append(label, colours.root);
      } else if (row.editable) {
        const multiline = row.kind === 'text';
        const input = multiline
          ? new TextContentEditor([{ kind: 'literal', value: row.value ?? '' }], () => {}, {
              literal: true,
              label: row.label,
              className: 'property-input property-text',
            }).textarea
          : element('input', 'property-input');
        if (input instanceof HTMLInputElement) input.type = 'text';
        input.value = row.value ?? '';
        input.placeholder = row.mixed ? 'Mixed' : '';
        input.id = `property-${row.key}`;
        input.dataset.original = input.value;
        input.setAttribute('aria-label', row.label);
        label.htmlFor = input.id;
        if (row.kind === 'length') {
          dimension(input, row.label, caption);
          input.dataset.original = input.value;
        }
        if (row.kind === 'point') {
          dimensionPoints(input, row.label, caption);
          input.dataset.original = input.value;
        }
        input.title = [
          row.origin,
          multiline
            ? 'Enter inserts a line break; Ctrl/Cmd+Enter or Tab completes pending fields; Escape reverts them'
            : 'Enter or Tab completes pending fields; Escape reverts them',
        ]
          .filter(Boolean)
          .join('\n');
        input.addEventListener('input', () =>
          this.draft.stage({ [row.key]: readDimension(input) }),
        );
        const editor = element('div', 'property-editor');
        editor.append(
          row.kind === 'colour'
            ? appearanceControl(input, 'colour', () => {
                finish();
              })
            : input,
        );
        if (multiline && row.key !== 'drawing_text') {
          const apply = element('button', 'plain property-apply', 'Apply');
          apply.setAttribute('aria-label', `Apply ${row.label}`);
          apply.addEventListener('click', finish);
          editor.append(apply);
        }
        group.append(label, editor);
      } else {
        const value = element(
          'div',
          `property-value${row.kind === 'text' ? ' property-text-value' : ''}`,
          row.display,
        );
        unitPresentation(value, (node) => {
          const display = row.coordinates
            ? formatCoordinates(row.coordinates)
            : row.kind === 'length' && row.value !== null
              ? formatLength(row.value)
              : row.display;
          node.textContent = display;
          node.title = `${display}\n${row.reason}`;
          node.setAttribute('aria-label', `${unitName(row.label)}: ${display}`);
        });
        group.append(label, value);
      }
      if (textOnly && row.key === 'drawing_style') {
        label.textContent = 'Text style';
        if (rows.some((property) => property.origin.includes('Object override')))
          group.append(element('small', 'property-label', 'Local overrides'));
      }
      groupFor(category(row.key), titles[category(row.key)]).append(group);
    }
    if (picture?.picture) {
      const fields = new PictureFields(
        structuredClone(picture.picture),
        true,
        () => this.draft.stagePicture(picture.target.id, fields.value),
        finish,
        this.sections,
        (active) => {
          if (active) this.draft.stagePicture(picture.target.id, fields.value);
          this.draft.setImporting(active);
        },
      );
      const remove = element('button', 'plain', 'Remove picture');
      remove.addEventListener('click', () => {
        this.draft.stagePicture(picture.target.id, null);
        finish();
      });
      this.objectActions().append(remove);
      shell.inspector.prepend(fields.root);
    }
    for (const control of shell.inspector.querySelectorAll<HTMLElement>('input,textarea,select')) {
      controlHelp(
        control,
        control instanceof HTMLTextAreaElement
          ? 'Text: Enter adds a line. Ctrl/Cmd+Enter or leaving a field completes valid pending changes together; Escape reverts pending fields.'
          : 'Enter completes valid pending changes; Tab moves between controls; Escape reverts pending fields.',
      );
    }
    shell.inspector.scrollTop = scroll;
  }
}
