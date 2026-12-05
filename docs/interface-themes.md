# Interface themes

ŒCAD's interface palette, light/dark mode and density are independent workspace
preferences. This contract covers application chrome; authored drawing colours,
paper, images and electrical meaning keep their existing document/render owners.
New workspaces default to Charcoal, a neutral light/dark palette with a subdued blue selection. Prism shares the Charcoal surfaces and uses violet for primary actions and templates, blue for selections and sheets, and pink for symbols. Its focus rings blend pink into violet along the control border. Legacy version 1 preferences retain Verdant. Other palette choices are Verdant (green), Harbour (cool blue) and Kiln
(warm copper), plus Cobalt (blue), Tangerine (orange), Teal and Tomato
on neutral grey structural surfaces, each with light and dark variants. System
follows the OS mode without changing the chosen palette. These are ŒCAD-owned palettes.

Sheet, template and symbol canvases layer the shared `--canvas-surround-gradient`
over their theme's `--canvas-surround` colour. The static radial gradient adds a
neutral highlight near the upper centre and darker edges. Editor paper boundaries
use the shared `--paper-shadow` filter for depth; ink and grid are not filtered.
Both treatments are workspace presentation, independent of authored colours and
exports. Canvas focus does not add a surrounding accent border.

## SolidCraft analysis

Source reviewed on 2026-11-21:

- [Theme token contract](https://github.com/tangency-labs/solidcraft/blob/main/crates/theme/src/lib.rs)
- [Brand/interface licence](https://github.com/tangency-labs/solidcraft/blob/main/LICENSE-BRAND)
- [Repository notice](https://github.com/tangency-labs/solidcraft/blob/main/NOTICE)

SolidCraft separates theme tokens from its UI kit and built-in looks. The token
contract provides surface/control roles and tab accent ramps, while the host
resolves theme inputs. Its implementation uses Rust/egui; ŒCAD uses DOM/CSS
inside Tauri, so it is not a drop-in CSS framework.

The current licence explicitly includes the theme tokens, palettes, UI kit and
built-in themes in separately licensed interface material. Use in another
program requires maintainers' written permission. Earlier releases retain their
original licences, but no earlier revision's asset provenance was audited here.
No SolidCraft code, palettes, icons or theme files were imported. Exact built-in
style reuse is outside this delivery; no permission-dependent work is pursued.

Our recommendation is a renderer-appropriate semantic token system with
independently authored palettes, keeping theme content separate from controls.
This lets palette changes reach shared controls without replacing the frontend.

## Implemented ownership

| Owner | Responsibility |
| --- | --- |
| [themes.css](../apps/desktop/src/styles/themes.css) | Chrome surface, text, selection, primary action, error and editor identity colours, with light/dark palette variants |
| [base.css](../apps/desktop/src/styles/base.css) | Shared layout, density and dimensions; paper tokens remain independent |
| [appearance-preferences.ts](../apps/desktop/src/workspace/appearance-preferences.ts) | Palette catalogue/type, strict storage decoding, current preview and applied baseline, System mode and cross-window commits |
| [appearance-page.ts](../apps/desktop/src/workspace/appearance-page.ts) | Native palette/mode/density radios using the existing shared preference lifecycle |
| [appearance.css](../apps/desktop/src/styles/appearance.css) | Small palette samples; sample colours intentionally do not follow the currently selected palette |
| [selection-surfaces.css](../apps/desktop/src/styles/selection-surfaces.css) | Shared selected fill/ink, selected icon/metadata overrides and retained hover treatment |
| [editor-tabs.css](../apps/desktop/src/styles/editor-tabs.css) | One shared bottom pill track, with identity colour roles and no document/session ownership |

Components consume roles such as `--panel`, `--text`, `--selection`,
`--accent-solid` and `--accent-ink`; they do not branch on palette names.
Light and dark variants explicitly pair foregrounds with their backgrounds.
Sheet blue, template violet and symbol amber supply a second identification cue
on unselected pill icons and a few matching ribbon glyphs. Selected pills and
ribbon tabs use the global selection fill and its paired ink. Labels, distinct icons, selection weight and outlines remain usable
without colour recognition. Error red retains its own meaning.

The existing `ecad.appearance.v1` storage key is retained to avoid parallel
competing owners. Version 1 payloads load as Verdant without rewriting bytes.
Only an explicit changed Apply/OK writes version 2, adding a palette identity.
Unknown versions/fields/palettes retain their original bytes until explicit
Reset appearance and Apply/OK. Apply advances the baseline; Cancel restores the
latest applied baseline, including newer external commits. Existing local
previews stay visible during cross-window commits. Failed writes keep the
session choice and report the failure. Palette changes do not enter project undo.

## Adding or changing a palette

1. Change token values in `themes.css`. To add a family, provide light and dark
   selectors and add one stable ID/label to `paletteChoices` in the preference
   owner. Existing components need no palette-specific edits.
2. Add its three-colour sample in `appearance.css` and extend the palette matrices
   in the token/browser checks. Never reuse an existing ID for a different family.
3. Run `node --test tests/theme-tokens.test.mjs` from `apps/desktop`, then the
   normal UI/desktop gates. Check actual editor/dialog screenshots at minimum
   width, both modes and densities before claiming visual acceptance.

The offline token check requires at least 4.5:1 for normal/muted chrome text,
selected labels and primary button labels, plus 3:1 for editor identity glyphs.
It covers all eighteen variants and verifies the selected fill/ink pairs.
Charcoal and Prism use light ink on subdued dark selections. The other dark-mode palettes use saturated fills with dark text and icons.
Selection foregrounds override semantic icon and muted metadata colours, and
hover preserves the selected fill. Light mode uses an explicit white or dark
foreground paired with each fill. Focus/outline ink can be darker than the
bright fill to remain visible against light fields.
It caught low-contrast muted labels in the first light palettes; those values
were darkened. It is not a full accessibility audit or webview verification.

## Future extension boundaries

A larger theme catalogue can use preview tiles backed by the same owner. If
user-authored themes are requested, use a versioned data-only token format,
strict role/colour validation and whole-candidate installation. Do not import
arbitrary CSS or overwrite unsupported saved files. Keep imported palette
identity separate from light/dark following and density. Validate every
foreground/background pair before installation and retain recovery/reset paths.
Theme-file import/export and file watching are not implemented by this slice.

Structural border levels, separate control/surface radii and more detailed
semantic icon accents should be introduced when actual styling calls for them.
Avoid expanding this into an unused general skin/plugin framework. Existing
legacy feature styles still contain literal colours; this delivery centralizes
the shared chrome palette rather than claiming all drawing/render colours are
now theme-controlled.

See [ADR 0129](decisions/0129-interface-palettes-and-bottom-editor-pills.md) and
[current verification](implementation-checklist.md#interface-palettes-and-bottom-editor-pills-2026-11-21).
