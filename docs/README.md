# Documentation guide

Use these documents in order when starting work:

| Document | Owns |
| --- | --- |
| [Product scope](product-scope.md) | Product intent, requirements, deferred scope and the original end-to-end milestone |
| [Capability checklist](implementation-checklist.md) | Current behavior, headless/UI distinctions and recorded verification limits |
| [Roadmap](roadmap.md) | One ordered queue of remaining design and integration work |
| [Desktop prototype](desktop-prototype.md) | Setup, working user flows and host limitations |
| [Architecture](architecture.md) | Ownership, dependencies, persistence and integration invariants |
| [Coding standards](coding-standards.md) | Implementation and maintainability conventions |
| [Testing strategy](testing-strategy.md) | Required checks, platform evidence and scalability methodology |

## Feature contracts

These documents specify behavior and acceptance criteria. A requirement in a contract does not imply it is implemented. Current status belongs in the checklist; work ordering belongs in the roadmap.

| Area | Contracts |
| --- | --- |
| Shared workspace | [UI design specification](ui-design-specification.md), [UI integration proposal](ui-integration-plan.md), [interface themes](interface-themes.md), [editor tabs](editor-tabs-plan.md), [workspace/sheets](workspace-and-sheet-implementation.md), [contextual editors](contextual-editor-integration.md), [layout delivery record](ui-layout-tasklist.md) |
| Drawing and input | [Drawing workflows](drawing-workflows.md), [keyboard/actions](keyboard-actions.md) |
| Templates | [Sheets and metadata](sheets-and-templates.md), [template editor](template-editor-plan.md) |
| Symbols and electrical authoring | [Symbol library/editor](symbol-library-and-editor-plan.md), [two-device workflow](electrical-authoring-plan.md), [electrical fields and numbering](electrical-fields-and-numbering.md), [junctions and cable structure](electrical-topology.md), [connectors and cable views](electrical-topology.md#connectors-and-cable-attachments) |
| Hierarchy and libraries | [Hierarchy and shared revisions](hierarchy-and-revisions.md) |
| Manufacturer selections | [Manufacturer parts](manufacturer-parts.md), [symbol/MFP assignment tidy-up](symbol-mfp-assignment-plan.md) |
| Reports and pinouts | [Connection reports](connection-reports.md), [connection labels](connection-labels.md) |

## History and maintenance

[Decision records](decisions) explain choices at the time they were made. Later decisions may extend or supersede earlier ones; do not read a dated prototype boundary as current status. The [implementation history](implementation-history.md) preserves the former incremental checklist, and the [2026-11-10 scope review](scope-review-2026-11-10.md) is retained as a superseded assessment.

When behavior changes, update its contract and the capability checklist, then close or refine the corresponding roadmap item. Record consequential choices in an ADR. Keep gate counts and platform evidence in the checklist rather than copying them into every feature document. Do not append new delivery diaries to the archived history or create competing “next steps” lists.
