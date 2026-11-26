# 0096 — Actionable cable and spare diagnostics

Date: 2026-11-18

Status: implemented; current verification is recorded in the capability checklist.

## Derived categories and counts

Project diagnostics now distinguishes unconnected terminals, a single free conductor end, a conductor with both ends free, and an empty cable grouping. These are valid draft/spare states, not electrical-rule errors. Both-free conductors have one physical-object row carrying A and B explicitly; the single-end accessor is `None` for that case, and callers use `free_ends()` or the structured kind rather than treating row count as end count.

Each core diagnostic retains its actual cable identity and current designation. An empty cable means zero member conductors; a cable containing only unterminated cores is not empty. Standalone conductors remain distinct from cable cores. Summary counts preserve all free A/B ends, including both ends of a grouped row. Deterministic order is terminals, conductors, then empty cables, each by typed identity.

The query reads actual occurrence/terminal/conductor/cable records. Drawing copies and bundled reusable source bodies add no physical objects. It changes neither authoritative data, history, checkpoint nor document revision. Invalid references and mappings remain rejected model/load errors and never become diagnostic drafts. No persistent spare-intent flag, engineering severity/rating check or new storage schema is introduced.

## Exact review entry points

Each conductor row can open the existing registered Review wire endpoints operation. A single free B end is preferred initially by the endpoint editor; otherwise its existing A default remains. The review still shows both actual ends and changes nothing without Preview/Apply. Core rows can open their actual owning cable, and empty-cable rows open that grouping. The cable review captures an explicit selected cable (or the selected conductor's owner) rather than silently choosing New cable.

Sheet locations remain explicit anchors/routes in real placed sheets. Unplaced views do not invent sheet locations, and empty cables do not borrow their endpoint devices' drawings as a cable representation. Electrical inspection and the review entry points remain available without a drawing sheet.

## Captured action and asynchronous guards

Diagnostic buttons retain typed targets and the original report revision. Field completion, identity inspection and asynchronous replies are checked before opening a review. An intervening edit requires Refresh, including undo/redo back to equal contents or reopening the same file under a new runtime session. A diagnostic action never rebases itself to a field edit's newer revision or substitutes the active selection.

Review entry uses the ordinary shared action delivery helper, registry and dispatcher. Endpoint eligibility is queried for the captured physical conductor rather than a cached canvas selection. Backend dispatch revalidates the original context. Tool, text/IME, editor and lifecycle guards remain in force; review buttons follow shared active-editor/tool locks. A delayed action that becomes stale cannot open a review against a newer document. Cancelling a review preserves the diagnostic observation and document/history.

Structured bridge kinds, free-end arrays, cable targets and exact string counts remain separate from application records and persistence. There is no durable diagnostic cache. Existing report-pane invalidation removes old links after document changes and supplies Refresh. Public diagnostic callers must account for the new categories and grouped both-free rows.

## Remaining work

The R3 electrical-field and numbering contracts, plus junction/splice/shield/pair/bridge semantics, still require decisions before authoring those features. This slice supplies navigation and review of existing model states, not electrical analysis or standards compliance. The [roadmap](../roadmap.md) retains delivery order.
