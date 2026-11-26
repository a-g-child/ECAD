/** Transient link between one canvas and the vertex table for its selected artwork. */
class VertexSelection {
  owner: string | undefined;
  index: number | null = null;
  tableOpen = false;
  selectRow?: (sourceIndex: number) => void;

  constructor(private svg: SVGSVGElement) {}

  inspect(owner?: string) {
    this.selectRow = undefined;
    if (owner !== this.owner) {
      this.owner = owner;
      this.tableOpen = false;
      this.highlight(null);
    }
    return this;
  }

  highlight(index: number | null) {
    this.index = index;
    for (const handle of this.svg.querySelectorAll<SVGElement>('[data-vertex-source]'))
      handle.classList.toggle('inspected-vertex', this.matches(handle));
  }

  private matches(handle: SVGElement) {
    return (
      this.index !== null &&
      handle.dataset.vertexOwner === this.owner &&
      Number(handle.dataset.vertexSource) === this.index
    );
  }

  bind(handle: SVGElement, owner: string, index: number) {
    handle.dataset.vertexSource = String(index);
    handle.dataset.vertexOwner = owner;
    handle.classList.toggle('inspected-vertex', this.matches(handle));
    handle.addEventListener('pointerdown', (event) => {
      if (event.button === 0 && !event.shiftKey && owner === this.owner) this.selectRow?.(index);
    });
  }
}

const canvases = new WeakMap<SVGSVGElement, VertexSelection>();
export function vertexSelection(svg: SVGSVGElement) {
  let selection = canvases.get(svg);
  if (!selection) {
    selection = new VertexSelection(svg);
    canvases.set(svg, selection);
  }
  return selection;
}
export type { VertexSelection };
