/** Adapt union-inspected drawing fonts to the common palette; commands retain captured targets. */
import type { PropertyRow } from '../../bridge/types';
import { FontPalette } from '../../shared/controls/font-palette';
import type { FontProperties, FontProperty } from '../../shared/text/font-properties';
const keys: Record<FontProperty, string> = {
  font: 'font_family',
  height: 'text_height',
  colour: 'drawing_colour',
  bold: 'text_bold',
  italic: 'text_italic',
  horizontal: 'text_horizontal',
  vertical: 'text_vertical',
};
export function schematicFonts(
  rows: PropertyRow[],
  stage: (changes: Record<string, string | null>) => void,
  complete: () => void,
) {
  const paletteKeys = {
    ...keys,
    colour: rows.some((r) => r.key === 'symbol_text_colour') ? 'symbol_text_colour' : keys.colour,
  };
  const font = rows.find((r) => r.key === paletteKeys.font && r.editable);
  if (!font) return null;
  const supported = rows.filter(
    (r) => Object.values(paletteKeys).includes(r.key as typeof paletteKeys.font) && r.editable,
  );
  const style: FontProperties = {};
  const mixed: FontProperty[] = [];
  for (const [key, id] of Object.entries(paletteKeys)) {
    const row = supported.find((r) => r.key === id);
    if (!row) continue;
    (style as Record<string, unknown>)[key] =
      key === 'bold' || key === 'italic' ? row.value === 'true' : (row.value ?? '');
    if (row.mixed) mixed.push(key as FontProperty);
  }
  const palette = new FontPalette(
    [style],
    'Text',
    (key) => {
      stage({ [paletteKeys[key]]: style[key] == null ? null : String(style[key]) });
    },
    complete,
    {
      mixed,
      labels: {
        font: font.label,
        height: supported.find((r) => r.key === paletteKeys.height)?.label,
      },
      field: (key, input) => {
        const row = supported.find((r) => r.key === paletteKeys[key])!;
        input.dataset.propertyKey = row.key;
        input.title = `${row.origin ?? ''}\n${row.applicable} applicable · ${row.unsupported} unsupported · Enter applies`;
      },
    },
  );
  for (const input of palette.root.querySelectorAll<HTMLInputElement>('[data-property-key]')) {
    const host = input.closest(
      '.font-palette-size,.font-palette-family,.font-palette-colour-field',
    ) as HTMLElement;
    host.dataset.property = input.dataset.propertyKey;
  }
  return { root: palette.root, keys: supported.map((r) => r.key) };
}
