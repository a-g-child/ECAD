# 0138 — Path and two-point shape guidance

Date: 2026-11-21

Status: accepted

## Decision

Extend UI3.3 guidance to the retained sheet path and line/rectangle controllers.
Extract the text/symbol panel's actual shared presentation into CanvasToolPanel:
scrollable content, stable live stage/instruction, local error, non-live feedback,
and real action buttons outside the scroll body. Text/symbol placement delegates
to it without changing retained fields, units, ownership or token semantics. A
scoped hidden rule keeps inactive guided panels out of the canvas and focus tree.

Paths show start, next-point and continue/finish stages from accepted vertex count.
Keep Add, Back, Finish and Cancel exposed. Exact position uses the same initially
expanded native disclosure. Numeric Enter still adds; canvas Enter still finishes;
Backspace removes the last accepted vertex. Invalid previews retain raw input and
accepted vertices and cannot make an earlier token committable. Error messages
remain local; repeated pointer feedback does not rewrite identical live messages.
Preserve the existing ordered intent pump: accepted clicks do not coalesce into
pointer-only previews, and pending validation resolves before Finish.

Line/rectangle tools now have a non-modal start/finish guide and an explicit Cancel
button. They retain click–click and drag-release completion; no inactive Finish
button suggests a new confirmation step. The existing two-point gesture owns
capture and completion, and the existing preview/token pipeline owns validation.
Cancellation and begin/commit failure cleanup retain their current lifecycle.

Bind delayed shape preview work to the generation, session and start-point tail
captured before awaiting. A replaced tool must not send an old endpoint into a
new session. Guard late initialization, vertex-add and commit replies before
updating/clearing/selecting through the current controller; stale failures and
finally handlers cannot reset a replacement tool's state. Clear resets transient
commit/phase/tail state. These are source-lifetime guards, not new model commands.

Native disclosure Enter/Space/Tab stay with the summary control at the shared
desktop input boundary. Escape retains the existing tool cancellation path, and
other shortcuts retain their existing routing. Repeated Enter/Space do not toggle
the disclosure repeatedly. Coordinate composition waits for composition end,
and repeated coordinate Enter does not enqueue more vertices.

## Verification and remaining scope

Controller/gesture tests cover accepted-point stages, Back/Finish order, exact
closed tokens, invalid coordinates retaining vertices, composition/repeats,
line/rectangle two-point completion, replaced initialization/start/commit work,
and native disclosure keys without accidental tool finish/snap cycling. Existing
text/symbol tests exercise the extracted presentation too. Real-state browser
cases add path guidance/disclosure/error/footer checks and shape start/finish/
cancellation with unchanged model state. Their execution remains subject to
sandbox browser-host restrictions.

This delivers UI3.3b for sheet path, line and rectangle. Movement/layout, wire and
route editing guidance remain later slices. Panel repositioning, remembered
placement, dragging and broader failure recovery still need their own contracts.
Registry inventory remains 133; no persistence, source ownership, authored geometry,
snapping policy or committed command/undo semantics change. Geometry overlap does
not create electrical connectivity.
