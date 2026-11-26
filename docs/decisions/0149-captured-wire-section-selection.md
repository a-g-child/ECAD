# 0149: Captured wire section selection

Date: 2026-11-23

Status: implemented; verification recorded in the implementation checklist. ADR 0150 supersedes the temporary section-delete guard with a reviewed real electrical cut.

A plain click selects a complete wire route. A subsequent plain click on that sole selected route picks the section under the pointer, without a double-click timing dependency. Further clicks change sections. Shift-click retains whole-object toggle semantics; a click on a route in a multi-selection first narrows to that whole route. Drags remain the existing threshold-based segment/vertex gestures and do not become click selection on release. Escape returns to whole-path selection; clearing/changing the owning selection removes the section.

The SVG selection owner stores a display-only route key, source segment index and original endpoints. Nearest-segment display picking supports horizontal, vertical and diagonal sections with a bounded tolerance and original-order tie breaking. This is not a domain snap query or an electrical target. The selected section uses a solid accent overlay; the parent wire retains its authored colour. Whole-route handles return when section selection is cleared. Camera changes preserve it; geometry, document revision, sheet or owning selection changes clear it. Read-only same-revision projections may retain a geometrically matching section.

The existing exact captured context gains an optional route-segment index, addressing the sole selected route at that context's revision/view. Bridge validation rejects invalid indices, mixed/foreign targets and independent-editor contexts. Key sequence target comparisons include it. Edit wire path starts on that original index. The existing registry/dispatcher rejects whole drawing deletion while a section is selected, including native/browser shortcuts and captured action requests. A section must never cause fallback whole-wire deletion while true electrical cutting remains unimplemented.

The earlier connected replacement operation is now labelled Collapse section. It remains an explicit preview operation; canvas Delete/Backspace no longer invoke collapse. True Delete segment, independent wire-piece identities, floating-end intent, cable mapping and all-view cut review remain in the corrected integration tasklist. This slice adds no project/persistence schema or electrical edits.
