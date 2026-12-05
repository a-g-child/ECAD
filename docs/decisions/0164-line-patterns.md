# 0164: Portable line patterns across drawing editors

Status: accepted.

Stroke appearance supports Solid, Dashed, Dotted and Dash-dot through a typed
`LinePattern`. Graphical paths, analytic circles/ellipses, conductor routes and
placed symbol outlines resolve it independently through object, view, named
style and project fallback. The inspector establishes an explicit override even
when Solid equals the inherited value; **Use default** removes that override.
Creation presets retain the existing copy-on-create behavior. Route and graphical
path presets stay independent. Patterns never affect electrical connectivity.

Symbol definition artwork stores an optional per-shape pattern. Absence follows
the placed representation; an explicit Solid remains Solid. Text and electrical
pin leads do not acquire shape patterns. Definition edits, geometry operations,
copying, publication and explicit adoption retain the original history and
immutable-revision contracts. Template outlines store a concrete pattern and use
the existing whole-graphic property transaction; text and pictures reject
non-solid patterns.

The SVG renderer uses stroke-width multiples: dashed 6/3, dotted 0/4 with round
caps, dash-dot 6/3/0/3 with round caps. These lengths are document-space values,
so zoom does not change saved appearance. Invisible picking strokes remain
continuous across dash gaps. Custom dash lengths, phase, named-style authoring
UI, template borders/table rules and print/export parity remain future work.
Revisit pattern units when custom engineering linetypes or output renderers land.

Persistence retains the earliest compatible envelope and omits absent/default
pattern fields. Existing files load as continuous strokes. Pattern-bearing
projects require v35, symbol aggregates v5, standalone symbol libraries v4 and
standalone template variants v10. Downgraded envelopes and unknown pattern keys
reject before exposing a document. Even an explicit Solid symbol/object override
requires the new version because it preserves inheritance intent.

Verification covers property precedence/reset/invalid assignments, exact undo and
redo, symbol geometry and definition copying, project/library/template roundtrips,
version guards and browser edits in all three editors.
