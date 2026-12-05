/** Existing registered workflows applicable to one explicitly selected object. */
export function electricalContextActions(
  kind: string,
  origin: 'tree' | 'canvas' = 'tree',
): [string, string][] {
  const rows: [string, string][] = [['Properties', 'selection.properties']];
  if (['device', 'terminal', 'symbol'].includes(kind))
    rows.push(
      ['Manufacturer part mapping…', 'project.manufacturer_parts.edit'],
      ['Connection labels and profiles…', 'project.connection_labels.edit'],
    );
  if (kind === 'device') rows.push(['Move to subsystem…', 'project.hierarchy.edit']);
  if (kind === 'terminal') rows.push(['Expose terminal…', 'project.hierarchy.edit']);
  if (kind === 'port') rows.push(['Remove interface…', 'project.hierarchy.edit']);
  if (kind === 'subsystem')
    rows.push(
      ['Make local', 'project.subsystems.make_local'],
      ['Forget ancestry', 'project.subsystems.forget_ancestry'],
    );
  if (kind === 'cable')
    rows.push(
      ['Cables and cores…', 'project.cables.edit'],
      ['Cable part mapping…', 'project.cable_parts.edit'],
    );
  if (['conductor', 'route'].includes(kind))
    rows.push(
      ['Cables and cores…', 'project.cables.edit'],
      ['Review wire endpoints…', 'drawing.conductor.termination'],
      ['Number wire…', 'project.wires.number'],
    );
  if (['terminal', 'conductor', 'anchor', 'route'].includes(kind))
    rows.push(
      ['Trace physical connections', 'reports.trace'],
      ['Trace continuity', 'reports.continuity'],
    );
  if (origin === 'canvas' && (kind === 'route' || kind === 'cable'))
    rows.push([
      kind === 'route' ? 'Convert wire to cable' : 'Convert cable to wire',
      'drawing.connection.convert',
    ]);
  if (kind === 'route' || kind === 'cable')
    rows.push([
      kind === 'cable' ? 'Edit cable path…' : 'Edit wire path…',
      'drawing.route.edit_segment',
    ]);
  if (kind === 'symbol')
    rows.push(
      ['Connectors and cable attachments…', 'drawing.connectors.edit'],
      ['Edit symbol', 'symbol.open'],
    );
  if (kind === 'cable' && origin === 'canvas')
    rows.push(['Remove from drawing', 'drawing.selection.remove_from_drawing']);
  if (kind === 'object_label') rows.push(['Move precisely…', 'drawing.selection.move']);
  if (['anchor', 'label', 'polyline', 'picture', 'symbol'].includes(kind))
    rows.push(
      ['Move precisely…', 'drawing.selection.move'],
      ['Rotate…', 'drawing.selection.rotate'],
      ['Mirror…', 'drawing.selection.mirror'],
    );
  if (['anchor', 'label', 'polyline', 'picture', 'symbol', 'route'].includes(kind))
    rows.push(['Remove from drawing', 'drawing.selection.remove_from_drawing']);
  if (
    [
      'device',
      'subsystem',
      'cable',
      'conductor',
      'anchor',
      'label',
      'polyline',
      'picture',
      'symbol',
      'route',
    ].includes(kind)
  )
    rows.push(['Delete from project', 'drawing.selection.delete']);
  rows.push(
    origin === 'canvas'
      ? ['Find in explorer', 'selection.find_in_explorer']
      : ['Locate on drawing', 'selection.locate_on_drawing'],
  );
  if (origin === 'canvas')
    rows.push(['Copy', 'drawing.selection.copy'], ['Paste', 'drawing.selection.paste']);
  if (origin === 'canvas') rows.push(['Select other…', 'drawing.selection.other']);
  return rows;
}

/** Whole-selection operations; single-object electrical reviews are deliberately absent. */
export function selectionContextActions(origin: 'tree' | 'canvas'): [string, string][] {
  if (origin === 'tree') return [['Properties', 'selection.properties']];
  return [
    ['Properties', 'selection.properties'],
    ['Copy', 'drawing.selection.copy'],
    ['Paste', 'drawing.selection.paste'],
    ['Move precisely…', 'drawing.selection.move'],
    ['Rotate…', 'drawing.selection.rotate'],
    ['Mirror…', 'drawing.selection.mirror'],
    ['Delete from project', 'drawing.selection.delete'],
    ['Remove from drawing', 'drawing.selection.remove_from_drawing'],
    ['Select other…', 'drawing.selection.other'],
  ];
}
