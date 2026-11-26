# 0156 — Cable construction element identities

A library definition owns an ordered list of construction elements. Each element has a cable-local stable ID and an optional enclosing-element ID. The core slot links a conventional conductor to the physical fields used by the existing project creation preset. Names, slot numbers and tree order may change independently of element IDs. A screen owns a termination identity and can explicitly share an independent screen or drain termination. Enclosure alone creates no bond.

Older libraries retain their flat representation until the construction is applied and saved. The editor derives deterministic initial element IDs from legacy slots. Catalogue schema v5 validates the complete authored hierarchy before publication. Existing project instances keep their conductor identities and wiring.

Revisit the copy preset when adding explicit adoption or termination schedules. Those workflows need persisted mappings from definition-scoped termination keys to occurrence endpoints, including separate screen ends.
