# 0085: Symbol connector graphics and identifier placement

Date: 2026-11-12

Status: Accepted.

Symbol pins retain their stable identities and exact connection coordinates. `SymbolPinPresentation` additionally owns a circle/square/triangle/pill marker and an exact identifier-anchor offset in micrometres. The default is a circle with an identifier baseline 6 mm below its connection point, preserving existing sheet placement. Editor and catalogue previews now use that same offset instead of a separate 4 mm preview convention. Triangle and pill orientation follows the existing pin-facing field.

A shared marker renderer serves definition editing, library/placement previews and thumbnails. Live sheet, paper-review and adoption-preview anchors share one renderer that preserves real terminal numbering and existing inherited text appearance. Glyph size remains a renderer parameter; marker shape and label anchor are definition intent. These graphical edits never move a terminal anchor, reassign terminals, or create connectivity. Existing project occurrences remain pinned until explicit adoption.

Identifier X/Y fields store offsets from the connector, independently of the pin position. Dragging the identifier uses the existing captured symbol gesture and closed-preview pipeline. Pointer proposals snap the absolute identifier anchor through the same headless grid arithmetic as pin/artwork edits, then compute the checked relative offset. Numeric edits bypass snapping; Alt suppresses pointer snapping. Failed/stale proposals cannot commit an older label position. Undo restores the exact presentation, and group orthogonal transforms rotate/reflect the offset vector independently of the pivot while leaving text glyphs upright.

The existing symbol grid now defaults to visible, snapping enabled, at 1 mm spacing. Explicit saved workspace preferences remain authoritative. The Symbol ribbon exposes Grid settings as well as the shared footer toggle/long-press settings. Grid preferences remain workspace state, outside saved bodies and project history. Other editor kinds keep their independent preferences.

New graphical pin content writes project v19 / nested symbols v3 and standalone symbol-library v3. Optional marker/offset fields are emitted only when different from their defaults. Existing legacy symbols still write project v17 / library v1, and prior identified artwork/lead content still writes project v18 / library v2. Existing golden fixtures remain canonical. Older envelopes reject the new fields, preventing silent loss; readers retain all earlier supported versions. Bridge exact offsets remain strings and display-only positions remain floats.

Revisit when adding marker sizing, per-occurrence label overrides, or independently rotated text. Keep those explicit and separate from electrical identity and route attachment.
