# 0117: Remembered workspace layouts and honest Library access

Status: accepted for the next bounded UI2 delivery.

## Decision

View and command search expose registered, unbound Drafting layout, Inspecting layout and Reset workspace layout actions. Drafting opens the explorer and collapses Properties; Inspecting opens both panes. Reset restores Inspecting and explicitly replaces saved layout preferences. Existing header/rail toggles and Properties navigation remain available. The initial arrangement stays Inspecting for users without saved settings.

Pane choices are shared by the real sheet/template/symbol shell and remembered through reloads using `ecad.workspace-layout.v1`. Its strict, bounded payload contains version 1 and two boolean collapsed states. Manual toggles and explicit pane-opening navigation save the resulting choice. Ordinary selection updates do not choose a layout, and no responsive auto-collapse policy is introduced. Existing camera/resize behavior remains; layout changes do not invoke Fit or replace drawing geometry.

The core registry owns all three actions and their availability/repeat policy. Typed nonmutating host requests are shared across drawing and definition editors. Sheet property drafts survive layout changes unchanged. Pending template/symbol fields retain their existing guards; active tools/gestures and IME composition block layout changes. These requests do not edit authoritative projects, publish libraries, clear drafts or create undo entries. The registry inventory becomes 129; project/body/library schemas remain 31/9/7.

## Preference recovery

Malformed, oversized, mistyped and future-version preferences retain their exact stored bytes. The current session starts with Inspecting and may change its pane state without overwriting those bytes. The View menu explains recovery through Reset workspace layout. Unavailable or failed storage keeps session choices and reports the failure in the same location. Preferences are loaded on startup/reload; another window does not asynchronously resize this workspace.

## Library presentation

The Library ribbon contains only working Symbols and Drawing templates entries. Disabled placeholders for wires, standalone parts, shared blocks and revisions are removed from this everyday surface. A short note points project device/cable mapping to Electrical → Parts. This does not imply that those project reviews implement standalone part catalogues or subsystem catalogue publication/placement.

The duplicate File ribbon, broader pin/icon rollout, command search metadata, context actions and missing engineering integrations remain in the [UI integration plan](../ui-integration-plan.md). No theme, pane resizing system, default auto-collapse or multi-project desktop workflow is included.
