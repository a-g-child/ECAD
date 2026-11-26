# 0084: Explicit adoption of saved symbol revisions

Date: 2026-11-12

Status: Accepted.

A drawing selection can review and adopt an exact revision for occurrences of one symbol definition on the active sheet. The registered `drawing.symbol.update` action opens a comparison of saved artwork, local pin changes, real-terminal mappings and affected route geometry. Other occurrences stay pinned. The command lives in Drawing’s existing More… menu and the command palette, preserving the shared fixed ribbon dimensions. This deliberately bounds the first review; a project-wide usage browser is a separate future operation.

The review captures the original selection, project revision and immutable candidate bodies from the project and available external catalogue. A recommendation orders choices but never updates existing occurrences. A later library change cannot replace a captured body. Library read failures are shown explicitly; bundled revisions remain available offline. Removed catalogue definitions are excluded from new external offers; project bodies are retained. No publication or library metadata write occurs during adoption.

Surviving pin identities start with their previous real-terminal assignments. Added/replacement pins require explicit mappings. Each occurrence must still map every target pin one-to-one to every real terminal of its device. Different pin counts are incompatible until a separate electrical editing operation changes the device; adoption never creates/removes terminals or rewires conductors. Pin labels and coincident positions cannot infer electrical identity.

Anchor identities follow real terminals even when pin IDs change or assignments are explicitly exchanged. All selected occurrences and touching routes are preflighted together, with checked integer coordinates and deduplicated route movement. Common endpoint offsets translate the complete route once. Invalid geometry blocks the entire proposal. The preview is transient and retains its original revision; a new invalid preview invalidates the previous commit token. Commit consumes the closed proposal through the application dispatcher without querying the library or snap targets again.

Importing the exact body and adopting the selected occurrences is one project transaction. Exact inverse layouts restore body references, mappings, anchors and every affected route vertex; reversing movement is insufficient. Old bodies remain bundled, and saved projects reopen without their external library. Existing project/library schemas suffice. Pending reviews participate in native lifecycle guards and protect navigation/save operations until adoption or cancellation.

Revisit when adding project-wide usage selection, multipart/subset terminal mapping, or an explicit device-terminal topology editing workflow. Keep those operations distinct from this representation update, with their own coherent electrical validation and review.
