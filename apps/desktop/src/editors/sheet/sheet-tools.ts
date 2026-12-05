import { LineModifyTool } from './line-modify-tool';
import { RouteCutTool } from './route-cut-tool';
import type { PlacementContinuation } from '../../shared/tools/placement-continuation';
import { SubsystemAdoptionTool } from './subsystem-adoption-tool';
import { CablePartTool } from './cable-part-tool';
import { ManufacturerPartTool } from './manufacturer-part-tool';
import { ConnectionLabelTool } from './connection-label-tool';
import { HierarchyTool } from './hierarchy-tool';
import { TerminalBridgeTool } from './terminal-bridge-tool';
import { JunctionTool } from './junction-tool';
import { WireNumberingTool } from './wire-numbering-tool';
import { CableTool } from './cable-tool';
import { TerminationTool } from './termination-tool';
import { SymbolRevisionTool } from './symbol-revision-tool';
import { PlacementTool } from '../../shared/tools/placement-tool';
/** Compose the working sheet tools without introducing another action or command dispatcher. */
import type { Reply, Target } from '../../bridge/types';
import type { Shell } from '../../workspace/shell';
import type { DrawingCanvas } from '../../canvas';
import { MovementTool } from '../../movement';
import { LayoutTool } from '../../layout';
import { AnnotationTool } from '../../annotation';
import { PathTool } from '../../path';
import { PrimitiveTool } from '../../primitive-tool';
import { RouteSegmentTool } from './route-segment-tool';
import { WireTool } from './wire-tool';
export class SheetTools {
  readonly subsystemAdoption: SubsystemAdoptionTool;
  readonly cableParts: CablePartTool;
  readonly manufacturerParts: ManufacturerPartTool;
  readonly connectionLabels: ConnectionLabelTool;
  readonly hierarchy: HierarchyTool;
  readonly movement: MovementTool;
  readonly layout: LayoutTool;
  readonly annotation: AnnotationTool;
  readonly symbol: PlacementTool;
  readonly path: PathTool;
  readonly primitive: PrimitiveTool;
  readonly wire: WireTool;
  readonly modify: LineModifyTool;
  readonly routeCut: RouteCutTool;
  readonly routeSegment: RouteSegmentTool;
  readonly revision: SymbolRevisionTool;
  readonly termination: TerminationTool;
  readonly cables: CableTool;
  readonly numbering: WireNumberingTool;
  readonly junction: JunctionTool;
  readonly terminalBridges: TerminalBridgeTool;
  constructor(owner: {
    continuation: PlacementContinuation;
    shell: Shell;
    drawing: DrawingCanvas;
    apply: (reply: Reply) => Promise<void>;
    controls: () => void;
    status: (message: string, error?: boolean) => void;
    choose: (target: Target) => Promise<void>;
    cancel: () => void;
  }) {
    const { shell, drawing, apply, controls, status, choose, cancel } = owner;
    this.subsystemAdoption = new SubsystemAdoptionTool(owner);
    this.cableParts = new CablePartTool(owner);
    this.manufacturerParts = new ManufacturerPartTool(owner);
    this.connectionLabels = new ConnectionLabelTool(owner);
    this.hierarchy = new HierarchyTool(owner);
    this.revision = new SymbolRevisionTool(owner);
    this.termination = new TerminationTool(owner);
    this.cables = new CableTool(owner);
    this.numbering = new WireNumberingTool(owner);
    this.junction = new JunctionTool(owner);
    this.terminalBridges = new TerminalBridgeTool(owner);
    this.movement = new MovementTool(shell, drawing, apply, status, controls, () => {
      this.movement.clear();
      cancel();
    });
    this.layout = new LayoutTool(shell, drawing, apply, status, controls, () => {
      this.layout.clear();
      cancel();
    });
    this.annotation = new AnnotationTool(
      shell,
      drawing,
      apply,
      status,
      controls,
      choose,
      () => {
        this.annotation.clear();
        cancel();
      },
      undefined,
      owner.continuation,
    );
    this.symbol = new PlacementTool(
      shell,
      drawing,
      apply,
      status,
      controls,
      choose,
      () => {
        this.symbol.clear();
        cancel();
      },
      {
        kind: 'symbol',
        name: 'Symbol',
        field: 'Device designation',
        action: 'drawing.device.place',
      },
      owner.continuation,
    );
    this.path = new PathTool(shell, drawing, apply, status, controls, choose, () => {
      this.path.clear();
      cancel();
    });
    this.primitive = new PrimitiveTool(
      shell,
      drawing,
      apply,
      controls,
      choose,
      status,
      cancel,
      owner.continuation,
    );
    this.wire = new WireTool(owner);
    this.modify = new LineModifyTool(owner);
    this.routeCut = new RouteCutTool({
      ...owner,
      cancel: () => {
        this.routeCut.clear();
        cancel();
      },
    });
    this.routeSegment = new RouteSegmentTool({
      ...owner,
      cancel: () => {
        this.routeSegment.clear();
        cancel();
      },
    });
  }
  get activeRibbonTool() {
    if (this.modify.active) return this.modify.action;
    if (this.primitive.active) return this.primitive.actionId;
    if (this.path.active) return 'drawing.polyline.create';
    if (this.annotation.active) return this.annotation.actionId;
    if (this.symbol.active) return this.symbol.actionId;
    if (this.movement.active) return 'drawing.selection.move';
    if (this.layout.active) return this.layout.actionId;
    if (this.wire.active) return this.wire.actionId;
    if (this.routeSegment.active) return 'drawing.route.edit_segment';
    if (this.junction.active) return 'project.junctions.create';
    return this.active ? null : 'select';
  }
  get active() {
    return (
      this.subsystemAdoption.active ||
      this.cableParts.active ||
      this.manufacturerParts.active ||
      this.connectionLabels.active ||
      this.hierarchy.active ||
      this.movement.active ||
      this.layout.active ||
      this.annotation.active ||
      this.symbol.active ||
      this.modify.active ||
      this.path.active ||
      this.primitive.active ||
      this.wire.active ||
      this.routeSegment.active ||
      this.routeCut.active ||
      this.cables.active ||
      this.numbering.active ||
      this.junction.active ||
      this.terminalBridges.active ||
      this.termination.active ||
      this.revision.active
    );
  }
  clear() {
    this.subsystemAdoption.clear();
    this.cableParts.clear();
    this.manufacturerParts.clear();
    this.connectionLabels.clear();
    this.hierarchy.clear();
    this.movement.clear();
    this.layout.clear();
    this.annotation.clear();
    this.symbol.clear();
    this.modify.clear();
    this.path.clear();
    this.primitive.clear();
    this.wire.clear();
    this.routeSegment.clear();
    this.routeCut.clear();
    this.cables.clear();
    this.numbering.clear();
    this.junction.clear();
    this.terminalBridges.clear();
    this.termination.clear();
    this.revision.clear();
  }
  key(event: KeyboardEvent) {
    return (
      this.subsystemAdoption.key(event) ||
      this.cableParts.key(event) ||
      this.manufacturerParts.key(event) ||
      this.connectionLabels.key(event) ||
      this.hierarchy.key(event) ||
      this.numbering.key(event) ||
      this.junction.key(event) ||
      this.terminalBridges.key(event) ||
      this.cables.key(event) ||
      this.termination.key(event) ||
      this.modify.key(event) ||
      this.routeCut.key(event) ||
      this.routeSegment.key(event) ||
      this.wire.key(event) ||
      this.primitive.key(event) ||
      this.path.key(event) ||
      this.annotation.key(event) ||
      this.symbol.key(event) ||
      this.layout.key(event) ||
      this.movement.key(event)
    );
  }
  releaseAlt() {
    this.movement.releaseAlt();
    this.annotation.releaseAlt();
    this.symbol.releaseAlt();
    this.path.releaseAlt();
    this.wire.releaseAlt();
  }
}
