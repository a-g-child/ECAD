/** Build a captured template picture proposal without querying a later selection. */
import type { PictureTarget } from '../../shared/controls/picture-dialog';
import type { Context, Reply, TemplateCell, TemplateVariant } from '../../bridge/types';
import type { TemplateSelection } from './template-selection';
import type { TemplateProperties } from './template-properties';
import { send, inputId } from '../../bridge/transport';
export function templatePictureTarget(owner: {
  context: Context;
  proposal: ReturnType<TemplateProperties['proposal']>;
  variant: TemplateVariant;
  selected: TemplateSelection;
  selectedCells: TemplateCell[];
  cell: TemplateCell | null;
  apply: (reply: Reply) => Promise<void>;
  selectArtwork: (id: string) => void;
}): PictureTarget {
  const context = structuredClone(owner.context);
  const values = structuredClone(owner.proposal);
  const cell = values.cell && owner.selectedCells.length === 1 ? owner.cell : null;
  const selected = owner.selected;
  const graphic =
    selected.kind === 'artwork'
      ? owner.variant.graphics.find((g) => g.id === selected.id && g.kind === 'picture')
      : null;
  const picture = structuredClone(
    cell?.picture ??
      graphic?.picture ?? { data: '', mime: 'image/png' as const, fit: 'contain' as const },
  );
  const bounds = cell
    ? cell.bounds
    : graphic
      ? graphic.bounds
      : [owner.variant.paper[2], owner.variant.paper[4], '40000', '15000'];
  const id = graphic?.id ?? crypto.randomUUID().replaceAll('-', '');
  return {
    value: { picture, bounds: [...bounds] },
    cell: !!cell,
    existing: !!(cell?.picture || graphic),
    save: async (value) => {
      const proposal = structuredClone(values);
      if (cell && proposal.cell) {
        proposal.cell.picture = value?.picture ?? null;
        if (value) {
          proposal.cell.caption = '';
          proposal.cell.contents = [];
        }
      } else {
        proposal.graphics = proposal.graphics.filter((g) => g.id !== id);
        if (value)
          proposal.graphics.push({
            id,
            kind: 'picture',
            bounds: value.bounds,
            picture: value.picture,
            contents: [],
            points: [],
            font: 'sans-serif',
            text_height: '3500',
            stroke_width: '250',
            colour: '#283c46',
          });
      }
      const reply = await send({
        type: 'template_operation',
        context,
        action: 'template.properties.apply',
        source: null,
        values: proposal,
        input: inputId(),
      });
      await owner.apply(reply);
      if (!cell && value) owner.selectArtwork(id);
    },
  };
}
