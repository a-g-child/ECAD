/** One font and paragraph rendering contract for sheet annotations, artwork and table text. */
import type { FontProperties } from './shared/text/font-properties';
export function textAppearance(
  style: FontProperties | undefined,
  font: string,
  height: number,
  colour: string,
) {
  return {
    size: style?.height ? Number(style.height) / 1000 : height,
    attrs: {
      'font-family': style?.font ?? font,
      fill: style?.colour ?? colour,
      'font-weight': style?.bold ? 'bold' : 'normal',
      'font-style': style?.italic ? 'italic' : 'normal',
      'text-anchor':
        style?.horizontal === 'center' ? 'middle' : style?.horizontal === 'right' ? 'end' : 'start',
    },
  };
}
/** Free text anchors its first/middle/last line baseline; bounded cells align within their inset. */
export function textAnchorBaseline(
  value: string,
  baseline: number,
  height: number,
  vertical?: string | null,
) {
  const extent = (value.split(/\r\n?|\n/).length - 1) * height * 1.3;
  return baseline - (vertical === 'middle' ? extent / 2 : vertical === 'bottom' ? extent : 0);
}
