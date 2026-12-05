/** Existing electrical and review workflows, grouped without introducing new action authorities. */
import type { IconName } from '../shared/controls/icons';
import type { RibbonGroup } from './ribbon-definitions';

type Entry = [caption: string, label: string, icon: IconName, action: string];
function group(title: string, key: string, slots: number, entries: Entry[]): RibbonGroup {
  return {
    title,
    slots,
    customization: { key, defaults: entries.slice(0, slots).map((entry) => entry[3]) },
    commands: entries.map(([caption, label, icon, action]) => ({ caption, label, icon, action })),
  };
}

export const electricalGroups: RibbonGroup[] = [
  group('Devices', 'electrical.devices', 2, [
    ['Symbol', 'Place symbol', 'symbols', 'drawing.device.place'],
    ['Existing', 'Place existing device representation', 'blocks', 'drawing.symbol.place'],
    ['Labels', 'Connection labels and profiles', 'labels', 'project.connection_labels.edit'],
  ]),
  group('Wiring', 'electrical.wiring', 2, [
    ['Wire', 'Draw wire', 'wire', 'drawing.conductor.create'],
    ['Cable', 'Draw cable', 'cable', 'drawing.cable.create'],
    ['Endpoints', 'Review wire endpoints', 'endpoints', 'drawing.conductor.termination'],
    ['Route', 'Route existing conductor', 'wire', 'drawing.route.create'],
    ['Edit path', 'Edit wire path', 'path', 'drawing.route.edit_segment'],
    ['Number', 'Number wires', 'numbering', 'project.wires.number'],
  ]),
  group('Connections', 'electrical.connections', 3, [
    ['Junction', 'Create junction or splice', 'junction', 'project.junctions.create'],
    ['Bridge', 'Terminal bridges', 'bridge', 'project.terminal_bridges.edit'],
    ['Global labels', 'Global labels', 'labels', 'drawing.global_label.place'],
  ]),
  group('Cables', 'electrical.cables', 2, [
    ['Cores', 'Cables and cores', 'cable', 'project.cables.edit'],
    ['Connectors', 'Connectors and cable attachments', 'devicePart', 'drawing.connectors.edit'],
  ]),
  group('Hierarchy', 'electrical.hierarchy', 2, [
    ['Overview', 'Hierarchy overview and detail', 'hierarchy', 'project.hierarchy.edit'],
    ['Return', 'Return from hierarchy detail', 'back', 'hierarchy.back'],
  ]),
  group('Parts', 'electrical.parts', 2, [
    ['Device', 'Manufacturer part mapping', 'devicePart', 'project.manufacturer_parts.edit'],
    ['Cable', 'Cable part mapping', 'cablePart', 'project.cable_parts.edit'],
  ]),
];

export const reviewGroups: RibbonGroup[] = [
  group('Inspect', 'review.inspect', 2, [
    ['Diagnostics', 'Project diagnostics', 'diagnostics', 'reports.diagnostics'],
    ['Connections', 'Connection reports', 'report', 'reports.connections'],
    ['Trace', 'Trace physical connections', 'wire', 'reports.trace'],
    ['Continuity', 'Trace continuity', 'bridge', 'reports.continuity'],
  ]),
  group('Bill of materials', 'review.bom', 2, [
    ['Devices', 'Device bill of materials', 'blocks', 'reports.bom.devices'],
    ['Cables', 'Cable bill of materials', 'cable', 'reports.bom.cables'],
    ['Device BOM', 'Export device BOM CSV', 'export', 'reports.bom.export_devices'],
    ['Cable BOM', 'Export cable BOM CSV', 'export', 'reports.bom.export_cables'],
    ['Core mapping', 'Export cable core mapping CSV', 'export', 'reports.bom.export_cores'],
  ]),
  group('Export CSV', 'review.exports', 2, [
    ['Wire list', 'Export wire list CSV', 'export', 'reports.wires.export'],
    ['Devices', 'Export device inventory CSV', 'export', 'reports.devices.export'],
    [
      'Numbered wires',
      'Export numbered wire list CSV',
      'numbering',
      'reports.wires.export_numbered',
    ],
    ['Physical wires', 'Export physical wire list CSV', 'wire', 'reports.wires.export_physical'],
    ['Bridges', 'Export terminal bridges CSV', 'bridge', 'reports.terminal_bridges.export'],
    ['Cable structure', 'Export cable structure CSV', 'cable', 'reports.cable_structure.export'],
  ]),
  group('Revision updates', 'review.updates', 4, [
    ['Symbols', 'Review symbol revision', 'revisions', 'drawing.symbol.update'],
    ['Templates', 'Review template revision', 'revisions', 'drawing.templates.update'],
    ['Subsystems', 'Review subsystem revision', 'revisions', 'project.subsystems.update'],
  ]),
];
