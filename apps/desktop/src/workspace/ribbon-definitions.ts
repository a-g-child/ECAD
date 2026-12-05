import type { IconName } from '../shared/controls/icons';
import { electricalGroups, reviewGroups } from './ribbon-engineering';
/** Working command placement; action identity/availability/shortcuts remain in the core registry. */
export interface RibbonCommand {
  caption: string;
  label: string;
  icon: IconName;
  action?: string;
  select?: boolean;
  shortcutLabel?: boolean;
  menu?: RibbonCommand[];
}
export interface RibbonGroup {
  title: string;
  slots?: number;
  customization?: { key: string; defaults: string[] };
  commands: RibbonCommand[];
}
const command = (
  caption: string,
  label: string,
  icon: IconName,
  action: string,
  shortcutLabel = false,
): RibbonCommand => ({ caption, label, icon, action, shortcutLabel });

const cornerTools: RibbonCommand = {
  caption: 'Corners',
  label: 'Rectangle corner tools',
  icon: 'fillet',
  menu: [
    command('Fillet', 'Fillet rectangle corners', 'fillet', 'drawing.rectangle.fillet'),
    command('Chamfer', 'Chamfer rectangle corners', 'chamfer', 'drawing.rectangle.chamfer'),
  ],
};

function editorGroups(template: boolean): RibbonGroup[] {
  return [
    {
      title: 'Selection',
      slots: 2,
      commands: [
        { caption: 'Select', label: 'Select objects · Shift to add', icon: 'select', select: true },
        command(
          'Properties',
          template ? 'Template properties' : 'Properties',
          'properties',
          'selection.properties',
          !template,
        ),
      ],
    },
    {
      title: 'Insert',
      slots: 2,
      commands: [
        command(
          'Text',
          template ? 'Draw template text' : 'Create annotation',
          'text',
          template ? 'template.draw.text' : 'drawing.label.create',
          !template,
        ),
        command(
          'Picture',
          template ? 'Insert template picture' : 'Insert picture',
          'picture',
          template ? 'template.picture' : 'drawing.picture',
        ),
      ],
    },
    {
      title: 'Draw',
      slots: template ? 4 : 5,
      commands: [
        command(
          'Line',
          template ? 'Draw template line' : 'Draw line',
          'line',
          template ? 'template.draw.line' : 'drawing.line.create',
        ),
        command(
          'Path',
          template ? 'Draw template path' : 'Create graphical path',
          'path',
          template ? 'template.draw.polyline' : 'drawing.polyline.create',
          !template,
        ),
        command(
          'Rectangle',
          template ? 'Draw template rectangle' : 'Draw rectangle',
          'rectangle',
          template ? 'template.draw.rectangle' : 'drawing.rectangle.create',
        ),
        cornerTools,
        ...(!template
          ? [
              {
                caption: 'Modify',
                label: 'Modify lines',
                icon: 'chamfer' as const,
                menu: [
                  command('Trim', 'Trim lines', 'line', 'drawing.line.trim'),
                  command('Extend', 'Extend lines', 'line', 'drawing.line.extend'),
                  command('Fillet', 'Fillet lines', 'fillet', 'drawing.line.fillet'),
                  command('Chamfer', 'Chamfer lines', 'chamfer', 'drawing.line.chamfer'),
                  command('Offset', 'Offset lines', 'move', 'drawing.line.offset'),
                ],
              },
            ]
          : []),
        ...(template
          ? [
              command('Polygon', 'Draw template polygon', 'polygon', 'template.draw.polygon'),
              command('Circle', 'Draw template circle', 'circle', 'template.draw.circle'),
              command('Ellipse', 'Draw template ellipse', 'ellipse', 'template.draw.ellipse'),
            ]
          : [
              command('Polygon', 'Draw polygon', 'polygon', 'drawing.polygon.create'),
              command('Circle', 'Draw circle', 'circle', 'drawing.circle.create'),
              command('Ellipse', 'Draw ellipse', 'ellipse', 'drawing.ellipse.create'),
            ]),
      ],
    },
    {
      title: 'Arrange',
      slots: 4,
      ...(!template
        ? {
            customization: {
              key: 'drawing.arrange',
              defaults: [
                'drawing.selection.move',
                'drawing.selection.rotate',
                'drawing.selection.mirror',
              ],
            },
          }
        : {}),
      commands: template
        ? [
            command('Move', 'Move template artwork', 'move', 'template.artwork.move'),
            command('Delete', 'Delete selection', 'delete', 'drawing.selection.delete'),
          ]
        : [
            command('Move', 'Move selection', 'move', 'drawing.selection.move', true),
            command('Rotate', 'Rotate selection', 'rotate', 'drawing.selection.rotate', true),
            command('Mirror', 'Mirror selection', 'mirror', 'drawing.selection.mirror'),
            command('Align', 'Align drawing origins', 'align', 'drawing.selection.align'),
            command(
              'Distribute',
              'Distribute drawing origins',
              'distribute',
              'drawing.selection.distribute',
            ),
          ],
    },
    {
      title: template ? 'Tables' : 'Electrical',
      slots: 4,
      commands: template
        ? [
            command('Layout', 'Table layout', 'properties', 'template.table.layout'),
            command('Split', 'Split title-block cell', 'blocks', 'template.cell.split'),
            command('Merge', 'Merge title-block cells', 'blocks', 'template.cells.merge'),
            command('Boundary', 'Move table boundary', 'move', 'template.table.boundary'),
          ]
        : [
            command('Symbol', 'Place symbol', 'symbols', 'drawing.device.place'),
            command(
              'Existing',
              'Place existing device representation',
              'blocks',
              'drawing.symbol.place',
            ),
            command('Wire', 'Draw wire', 'wire', 'drawing.conductor.create'),
            command('Cable', 'Draw cable', 'cable', 'drawing.cable.create'),
            command('Delete', 'Delete selection', 'delete', 'drawing.selection.delete'),
          ],
    },
    {
      title: 'View',
      slots: 2,
      commands: [
        command(
          'Fit',
          template ? 'Fit template paper' : 'Fit drawing',
          'fit',
          'drawing.view.fit',
          !template,
        ),
      ],
    },
  ];
}

export const ribbonDefinitions: {
  id: string;
  label: string;
  groups: RibbonGroup[];
  management?: RibbonCommand[];
}[] = [
  {
    id: 'drawing',
    label: 'Drawing',
    groups: editorGroups(false),
    management: [
      command('Update symbols', 'Review symbol revision', 'symbols', 'drawing.symbol.update'),
      command(
        'Update templates',
        'Review template revision',
        'properties',
        'drawing.templates.update',
      ),
      command('Route conductor', 'Route existing conductor', 'wire', 'drawing.route.create'),
      command('Defaults', 'Drawing defaults and styles', 'properties', 'drawing.styles.edit'),
      command('Sheets', 'Sheets and paper', 'properties', 'drawing.sheets.edit'),
      command('Connections', 'Connection reports', 'report', 'reports.connections'),
      command('Diagnostics', 'Project diagnostics', 'report', 'reports.diagnostics'),
    ],
  },
  {
    id: 'projects',
    label: 'Projects',
    groups: [
      {
        title: 'Projects',
        commands: [
          command('Explore', 'Project explorer', 'folder', 'workspace.projects'),
          command('New', 'New project', 'document', 'document.new'),
        ],
      },
    ],
  },
  {
    id: 'library',
    label: 'Library',
    groups: [
      {
        title: 'Drawing templates',
        commands: [command('Templates', 'Drawing templates', 'properties', 'library.templates')],
      },
      {
        title: 'Definitions',
        commands: [
          command('Symbols', 'Symbol library', 'symbols', 'library.symbols.open'),
          command('Cables', 'Cable library', 'cable', 'library.cables.open'),
          command(
            'Manufacturer parts',
            'Manufacturer parts library',
            'devicePart',
            'library.manufacturer_parts.open',
          ),
        ],
      },
    ],
  },
  { id: 'electrical', label: 'Electrical', groups: electricalGroups },
  { id: 'review', label: 'Review', groups: reviewGroups },
  {
    id: 'template',
    label: 'Template',
    groups: editorGroups(true),
    management: [
      command('New', 'New template', 'properties', 'template.new'),
      command('Open', 'Open saved template', 'open', 'template.open'),
      command('Duplicate', 'Duplicate template', 'blocks', 'template.duplicate'),
      command('Save as new', 'Save as new template', 'save', 'template.save_as_new'),
      command('Artwork', 'Template text and graphics', 'properties', 'template.artwork.edit'),
      command('Revert fields', 'Revert property fields', 'undo', 'template.properties.revert'),
      command('Reload library', 'Reload template library', 'open', 'template.library.reload'),
      command('Add saved', 'Add saved revision to project', 'blocks', 'template.import'),
      command('Close', 'Close template editor', 'properties', 'template.close'),
      command('Discard', 'Discard template draft', 'undo', 'template.discard'),
    ],
  },
  {
    id: 'symbol',
    label: 'Symbol',
    groups: [
      {
        title: 'Definition',
        slots: 4,
        commands: [
          command('New', 'New symbol definition', 'symbols', 'symbol.new'),
          command('Save', 'Save symbol revision to project', 'save', 'symbol.save'),
          command('Library', 'Save symbol revision to library', 'save', 'symbol.library.publish'),
          command('Save as new', 'Save as new symbol', 'save', 'symbol.save_as_new'),
          command('Validate', 'Validate symbol', 'properties', 'symbol.validate'),
          command('Close', 'Close symbol editor', 'close', 'symbol.close'),
          command('Discard', 'Discard symbol draft', 'undo', 'symbol.discard'),
        ],
      },
      {
        title: 'Pins',
        slots: 2,
        commands: [
          command('Add pin', 'Add symbol pin', 'symbols', 'symbol.pin.add'),
          command('Place pin', 'Place symbol pin', 'symbols', 'symbol.pin.place'),
          command('Remove pin', 'Remove symbol pin', 'symbols', 'symbol.pin.remove'),
        ],
      },
      {
        title: 'Draw',
        slots: 4,
        commands: [
          command('Line', 'Draw symbol line', 'line', 'symbol.draw.line'),
          command('Rectangle', 'Draw symbol rectangle', 'rectangle', 'symbol.draw.rectangle'),
          cornerTools,
          command(
            'Duplicate',
            'Duplicate symbol selection',
            'blocks',
            'symbol.selection.duplicate',
          ),
          command('Delete', 'Delete symbol selection', 'delete', 'drawing.selection.delete'),
          command('Polygon', 'Draw symbol polygon', 'polygon', 'symbol.draw.polygon'),
          command('Circle', 'Draw symbol circle', 'circle', 'symbol.draw.circle'),
          command('Ellipse', 'Draw symbol ellipse', 'ellipse', 'symbol.draw.ellipse'),
          command('Text', 'Draw symbol text', 'text', 'symbol.draw.text'),
          command('Path', 'Draw symbol path', 'path', 'symbol.draw.path'),
          command('Arrange', 'Arrange symbol selection', 'move', 'symbol.selection.arrange'),
          command('Fit', 'Fit symbol definition', 'fit', 'drawing.view.fit'),
          command('Grid…', 'Symbol grid settings', 'properties', 'drawing.grid.settings'),
        ],
      },
    ],
  },
];
