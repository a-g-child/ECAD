# 0174. Record template publication order in the library

Accepted for the saved-template choosers.

Template revision IDs identify immutable content. Existing libraries store revisions in identity order and contain no publication dates or authored version numbers. A recommendation can move between revisions.

The library records newly published pins in append order. A saved-template choice can then display the recorded publication number within its definition. Re-publishing identical content adds no entry. Readers accept v1 libraries, and the writer emits v2 when a recorded publication exists. The file-store history check protects the recorded prefix alongside the immutable bodies. Legacy revisions remain individually selectable without a number.

Projects retain their exact variant pins and bundled bodies. Offline placement, template adoption and undo continue to use those pins. Revisit the catalogue-only numbering if exchanges between libraries or offline revision captions become a product requirement.
