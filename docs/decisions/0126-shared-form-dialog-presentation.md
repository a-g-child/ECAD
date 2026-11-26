# 0126 — Shared form-dialog presentation

Date: 2026-11-20

Status: accepted

## Decision

Extend the shared review frame to project properties, company/contact profiles,
drawing defaults and sheets/paper. Use the same compact header, visible feedback
and fixed footer as engineering reviews, with a primary Apply action last.
Move profile library Reload/Save beside the saved-profile selector and sheet
New/Move/Remove beside the sheet selector. Keep personal profile saves visibly
separate from the reviewed project import.

The frame accepts the existing native form as its content owner. Move the
original nodes inside that form; never detach controls from their form, replace
input nodes, duplicate submit listeners or add a global Enter handler. Metadata
and defaults keep their existing submit and multiline keyboard semantics.
Profile and sheet actions remain explicit button operations with their existing
captured proposals, draft guards, revision checks and exact undo behavior.

Project/profile fields and sheet fields retain their bounded scrolling owners;
the outer frame keeps the header, validation and actions visible. Sheets retain
extra width and their paper preview. On narrow windows, fields and preview stack
inside the scrolling body. Drawing defaults use the frame body as their scrolling
owner and retain the shared font, colour and exact-unit controls.

This is a presentation migration; no domain, storage, bridge or action-registry
contract changes. Specialised catalogue, symbol and template dialogs remain
separate work. Revisit the frame when another native form requires a different
scrolling contract rather than introducing a second modal implementation.

## Verification

Real Rust-backed browser coverage checks both densities at 960 × 640, bounded
geometry, fixed actions while fields scroll, native form ownership, multiline
Enter, visible invalid defaults, cancellation without document edits and the
sheet preview. Existing metadata, defaults, profile and sheet workflows cover
submit/preview/apply, literal values, exact history and persistence. Gate results
are recorded in the implementation checklist. Browser checks do not establish
native platform interaction on other operating systems.
