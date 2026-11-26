/** Tree glyphs describe object kinds; imported labels remain the accessible name. */
import type { IconName } from './icons';
import { icon } from './ui';

const kinds: Record<string, IconName> = {
  folder: 'folder',
  revision: 'revisions',
  removed: 'delete',
  table: 'table',
  cell: 'cell',
  pin: 'pinPoint',
  line: 'line',
  path: 'path',
  rectangle: 'rectangle',
  ellipse: 'ellipse',
  circle: 'circle',
  text: 'text',
  subsystem: 'hierarchy',
  device: 'parts',
  symbol: 'symbols',
  terminal: 'terminal',
  conductor: 'wire',
  cable: 'cable',
  view: 'sheet',
  route: 'path',
  anchor: 'anchor',
  label: 'text',
  polyline: 'path',
  picture: 'picture',
  port: 'port',
  project: 'folder',
  document: 'document',
  sheet: 'sheet',
};

export function treeIcon(kind: string): SVGSVGElement {
  // Bridge kinds are open strings. Unknown future kinds use an explicit generic glyph.
  const glyph = icon(Object.hasOwn(kinds, kind) ? kinds[kind] : 'object');
  glyph.classList.add('tree-icon');
  return glyph;
}
