# 0166: Reference-only symbol/MFP assignment

Status: accepted, 2026-11-29.

The mapper chooses a target symbol, an exact MFP and Automatic/Custom reference
correspondence. It shares one reference control across reusable library assignments
and actual project occurrences. Symbol-library and schematic targets are fixed.
Automatic resolves unique identical strings, including informational catalogue
references. It never matches by position, function, ratings or row order. Custom
uses the shared endpoint graph without mandatory previews or blank photo panels.
Mode switching retains the custom draft; explicit links and mode travel together.
Occurrence bindings take precedence over captured reusable library maps; a new
assignment reuses an existing exact pair map before starting a fresh Automatic map.

Requirements, source declarations, compatibility details and BOM remain separate
from this surface. Unknown electrical data requires no acknowledgement here and
remains Unverified internally; known hard mismatches still block application.
References never manufacture checked contact capabilities. Existing actual
terminal identities compose through captured symbol-pin bindings; unused MFP
connections and undrawn terminals are accounted for explicitly, without rewiring
or creating terminals. A necessary topology edit is a separate prerequisite.

Library mappings retain exact source revisions and immutable history. Legacy maps
without mode metadata are Custom; new pairs start Automatic. Library v5 records
Automatic intent; Custom-only libraries retain earlier canonical envelopes.
Assigned MFPs appear beneath symbols, with default-part management in the symbol
inspector. Future MFP label/pinout associations remain outside this implementation.

Project v36 stores occurrence mode, exact source revisions, endpoint reference
snapshots and actual terminal bindings independently of external catalogues. One
localized DevicePartChoice command updates electrical selection and reference
intent atomically; its inverse restores both exactly. Legacy state edits capture
that same inverse. Full validation rejects incomplete/foreign/duplicate bindings,
source disagreement and conflicts with existing representations. Pinned ownership,
original preview revisions, captured proposals, ordered drafts and IME guards stay
in force. Reusable electrical bodies still reject symbol-bearing content; repinning
cannot silently drop occurrence reference evidence.

Revisit when label/pinout-to-MFP integration or symbol-bearing reusable templates
are implemented. Do not extend this dialog with those authoring responsibilities.
