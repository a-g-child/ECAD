# Testing and platform strategy

Local verification is required; hosted checks may supplement it but must not be the only way to test. Routine tests use cached dependencies, isolated temporary files/repositories and no remote services. The [checklist](implementation-checklist.md#recorded-verification) records the latest passing gates and platform limits.

## Test responsibilities

| Layer | Protects |
| --- | --- |
| Domain/unit | Topology, identities, mappings, style precedence, structured geometry and deterministic snapping |
| Application | Command validation, failure without mutation, exact undo/redo, checkpoints and closed previews |
| Adapter/integration | Real save/reopen, strict schema/goldens/migrations, observed conflicts, library immutability/locks and local Git interoperability |
| Bridge | Exact string IDs/units/revisions, captured context, stale/replay rejection, lifecycle and projection contracts |
| Chromium/frontend | Real Rust-backed edits, tools, input protection, focus/pane stability, selection and delayed preview/field completion |
| Native | Actual webview/window roles, OS input/menus/dialogs/clipboard, native file behavior and packaging |
| Scale | Bounded reproducible growth, latency/resources and correctness under load |

Regression describes why a test exists, not a separate layer. Substantive bug fixes normally include a reproducer near the owning behavior. Prefer meaningful outcomes and failure cases over implementation-mirroring tests or a coverage percentage. Documentation-only edits require document/link checks, not an application build or new tests.

## Critical behavior to protect

- Stable electrical identities and explicit terminal/interface mappings; no connectivity from graphical coincidence. Repeated occurrences count independently; source bodies and drawing copies do not add equipment.
- Whole-candidate validation, atomic rollback and exact affected-state undo, including property override intent, connected-route geometry and fixed-origin transformations.
- Immutable publication outside project undo, explicit adoption, offline bundled bodies and advisory known-use coverage/freshness.
- Captured project/editor/revision targets across delayed requests, choosers, close/reload and shared monotonic input delivery. Preserve text/IME/local undo and reject native/frontend duplicates.
- Draft versus invalid-reference distinctions; errors retain exact input and typed navigation targets. Cancelled/failed operations preserve sessions, history, checkpoints and redo.
- Deterministic persistence/CSV, strict migrations, portable embedded assets and conflict handling. Current-value exports reject stale snapshots; explicit historical export remains distinct.
- Stable pane boundaries and contextual tool/inspector ownership through switching, long values, narrow windows, collapsed panes and asynchronous failures.

## Fixtures and failure handling

Browser pointer fixtures must respect mounted chrome: pan through real middle-button
input to expose a complete drawing gesture, verify hit delivery, and retain exact
geometry assertions. Do not force clicks through floating tool panels. Scope
chooser locators separately from subsequent tool panels, and restore temporary
project fixtures in `finally` when a case creates persistent objects.

Use small fixtures with explicit IDs and independently authored expected output. Temporary local Git repositories must exercise real branch/commit/checkout behavior without modifying the developer’s repository. Test failed IO, malformed/future schemas, missing assets, retained locks, stale callbacks and cancellation. Use explicit synchronization and bounded waits rather than timing-sensitive sleeps.

Golden files protect canonical persistence and selected projections; review intentional changes rather than regenerating expectations to conceal failures. Prefer semantic geometry/layout assertions over exact cross-platform screenshots. Include spaces/Unicode paths, line endings, extreme exact coordinates, legacy layout intent and same-lineage project copies where relevant.

## Local check profiles

These are the implemented commands, not an aspirational combined gate. Cargo operations use offline/locked dependencies; install/cache toolchains, npm dependencies and Chromium first. See [desktop setup](desktop-prototype.md).

| Command | Actual coverage | Use |
| --- | --- | --- |
| `cargo xtask ui-workflow "test name fragment"` | Case-insensitive literal substring of a browser test name. Accepts several quoted fragments and requires a passing match for each. | A changed interaction and its neighbours |
| `cargo xtask ui-smoke` | Production frontend build plus three existing Chromium workflows covering property editing and history, route movement and the overlay workbench | Completed UI slice |
| `cargo xtask quick` | Core dependency boundary, workspace fmt, all-target Clippy with warnings denied, workspace tests (`--tests`) | Routine core iteration |
| `cargo xtask full` | Boundary/fmt/Clippy, workspace all-target tests, doctests and no-dependency rustdoc with warnings denied | Integration or high-risk core changes |
| `cargo xtask ui` | `ecad-bridge` tests, frontend format check/build, Rust-backed Chromium workflows | Integration or changes with broad UI/bridge impact |
| `cargo xtask desktop` | Frontend format check/build; separate host fmt, all-target Clippy and tests | Native/host integration changes |
| `cargo xtask scale` | Separate optimized bounded headless probe and machine-readable results | Relevant scaling investigation; not routine correctness gating |
| `npm run desktop:build -- --debug` | Actual debug native build from `apps/desktop` | Available-host build/launch acceptance |
| `npm run test:native-library` | Actual Tauri/WKWebView DOM-driven library/editor smoke after building | Detached-window and related native handoff checks |

During an edit, select the smallest test covering the outcome. For example, use `cargo test --offline --locked -p ecad-domain <test-filter>` for a domain invariant, or `cargo xtask ui-workflow "shared headers" "overlay workbench"` for pane presentation. Browser workflow names live under `apps/desktop/tests`. Quote each fragment as one argument. Focused runs share the integration harness and ports. Finish one before starting another.

At slice completion, exercise adjacent workflows. Keep detailed electrical outcome tests in Rust and use Chromium where focus, placement, layout or bridge behaviour matters. At batch integration or release, run full, ui and desktop once on the integrated state. Run the relevant broader gate earlier for changes to persistence, undo/redo, topology, shared input or dispatch. Record failures and the scope of reruns alongside passing checks.

The browser harness defaults to a 90-second Rust-host startup budget. On hosts with slow cold executable launches, set `ECAD_UI_STARTUP_TIMEOUT_MS` explicitly to an integer from 1 to 300000. This changes only startup/restart readiness waits, not editor-interaction or assertion timeouts. Host exits report their captured output immediately; loopback binding requires the local execution permissions described in desktop setup.

`full` does **not** include the frontend or native host. `desktop` does not automate physical window input. A comprehensive native interaction/release-matrix profile is still planned; do not report it as passing. Every profile must fail clearly when requirements or checks are unavailable. Direct underlying commands remain available for diagnosis in `xtask/src/main.rs`.

For implementation, run the applicable gates before calling work ready and report checks that could not run. Do not rerun expensive unrelated suites after checks pass unless a new change or unresolved failure warrants it. Rust minimum version is recorded in manifests; an exact repository toolchain pin remains future work, not a reproducibility guarantee already delivered.

## Scalability experiments

Use scalability testing to discover what is feasible and comfortable to use, then set supported limits from evidence. Do not treat opening a huge synthetic file as proof that it can be edited productively. The scale profile must run locally without GitHub or network services.

Maintain three workload families:

- **Representative equipment:** A realistic car-scale project with varied devices, connectors, cables, spare cores, subsystem interfaces, sheets, labels, and image assets. Establish its counts from a worked design rather than equating all vehicles with one size.
- **Controlled growth:** Seeded generators scale one dimension at a time, then selected combinations. Include unique devices/conductors, repeated definitions versus expanded occurrences, hierarchy depth and fan-out, cross-boundary connections, visible drawing density, route bends/crossings, large selections, styles, labels, and assets.
- **Stress and soak:** Explicitly bounded cases beyond the intended working range, plus long edit/undo/save/open sessions. Check cancellation, resource-limit diagnostics, and memory recovery rather than requiring arbitrary extreme projects to meet interactive targets.

Version generator recipes, seeds, expected object counts, and scripted operations. Use increasing sizes with several points per dimension; compare trends and identify cliffs instead of relying on a single large fixture. Repetition-heavy projects must be accompanied by unique-definition cases so cache reuse does not conceal poor behavior on varied designs.

### Measurements

| Area | Measure |
| --- | --- |
| Open/navigation | Time to usable first view, hierarchy expansion, subsystem/view switching; report any pending load work separately |
| Interaction | Input-to-visible-preview latency, pan/zoom frame times, selection and hit-testing latency, time to commit a drag or bulk edit |
| Engine | Command validation/application time, affected objects visited, cache invalidation/rebuild work, complete-project validation/report time |
| Persistence/Git | Save/reopen time, serialized size, local status/diff time, branch reload time, and number of unrelated files changed |
| Resources | Peak and steady-state memory, core/frontend process usage where measurable, cache size, undo-history growth, and memory after document closure |
| Background work | Cancellation response, progress responsiveness, and foreground latency while indexing/validation/export runs |

Measure the headless engine separately from the native UI, then trace representative end-to-end operations so an improvement in one layer does not conceal latency elsewhere. Distinguish cold and warm application caches and document what is controlled; do not claim a cold filesystem cache unless the test environment actually establishes one.

For interactive workloads report latency distributions and frame-time outliers, not only averages or FPS. For expensive batch operations report repeated-run elapsed time and variability. Record sample counts and avoid presenting tail percentiles as meaningful when too few observations were taken.

A key architectural experiment is to enlarge unrelated subsystems while keeping the visible view and edited region fixed. A local edit should not start doing full-project work merely because unrelated content grows. Compare objects visited and invalidation counts as well as wall time. Also test changes with genuinely broad impact, such as a widely used style or shared-definition update: their costs must remain explicit rather than hidden by stale caches.

### Correctness under load

After scripted edits, verify connectivity, terminal mappings, instance counts, styles, and save/reopen results against expected invariants. Sample complete undo/redo cycles and compare semantic state. For selected generated projects, compare incremental results with an independent full recomputation/reference path where practical. Off-screen or lazily loaded data must not disappear from validation and reports.

Every run has time/work/memory guards where measurable. Exceeding a guard is a reported failed, interrupted, or out-of-range result, never an incomplete result presented as success. Preserve failing seeds and useful diagnostics. Resource-limit rejection must leave the project usable and saveable; an out-of-process harness can contain deliberately extreme runs.

### Baselines and decisions

Benchmark optimized builds with recorded revision, toolchain, OS/architecture, webview version, hardware, display settings, fixture version, seed, and relevant cache conditions. Use controlled repeated runs and investigate machine load before calling a timing change a regression. Compare like environments; a single developer machine cannot establish every supported platform's capacity.

Keep machine-readable results and a compact human-readable comparison of latency, memory, and workload size. Establish a reference hardware class and provisional responsiveness/resource budgets after the first prototype, then tighten them through actual use. No numeric capacity or latency guarantee is asserted at this planning stage.

Initially use performance changes as investigation signals. Introduce stable regression gates once baseline variance is understood, combining relevant absolute user-facing budgets with relative changes. An optimization must preserve correctness and be supported by a profile or a repeatable measurement; avoid adding caches, threads, or complexity on speculation.

Use the results to choose or revise indexing, route algorithms, scene generation, serialization boundaries, history storage, and explicit hierarchy/resource limits. Keep small reliable cases in ordinary regression checks; leave expensive sweeps and soak runs in the separate scale profile.

## Platform matrix

Target all three desktop families from the beginning; finalize minimum versions and CPU architecture coverage before selecting release tooling.

| Target | Areas needing native verification |
| --- | --- |
| Linux | Chosen distributions and system dependencies, WebKitGTK behavior, selected X11/Wayland coverage, fonts, clipboard/dialogs, packaging |
| Windows | WebView2 behavior, path and file-lock handling, keyboard conventions, display scaling, installer and asset resolution |
| macOS | WKWebView behavior, Command-key conventions, application menus, dialogs/clipboard, display scaling, bundle and asset resolution |

Tauri uses platform webviews rather than one bundled engine; see its [webview reference](https://v2.tauri.app/reference/webview-versions/) and [platform prerequisites](https://v2.tauri.app/start/prerequisites/). Browser-based frontend tests help but do not replace native host tests. Select automation after a prototype on all three targets; consult the current [Tauri testing guidance](https://v2.tauri.app/develop/tests/) rather than assuming one driver covers every setup.

The desktop gate also runs native-host Rust tests. Its embedded-configuration regression protects the requirement that native file-drop interception be disabled for internal sheet/tab HTML drops. A reported plus cursor with unchanged sheet order exposed this gap in Chromium-only gesture coverage. Configuration tests catch that integration setting but do not replace actual native pointer/drag validation on each platform.

Cross-compilation and compile checks detect some compatibility issues but cannot demonstrate runtime behavior. A local machine verifies its host; other platforms need actual native environments, whether developer machines, appropriate VMs, or supplementary CI. Tests and setup instructions must remain runnable outside hosted CI.

Cross-platform fixtures should cover spaces and non-ASCII paths, case differences, line endings, relative asset paths, font availability, DPI/zoom, numeric precision, and portable Git serialization. Specify project-file newline and numeric conventions independently of host defaults.

## Completion standard

The desktop browser harness honors Cargo's `CARGO_TARGET_DIR` when locating its real Rust host executable as well as building it. A separate existing target cache can therefore avoid contention with an editor-owned root Cargo check. For example, run focused browser tests from `apps/desktop` with an absolute `CARGO_TARGET_DIR` pointing to `apps/desktop/src-tauri/target`. The tests still compile the current offline/locked workspace crates and use the real bridge; this changes build location, not model behavior or test coverage. Keep screenshots in the normal `target/ui` artifact location and report incomplete aggregate checks separately.

A feature is ready when its contract is documented, relevant automated behavior and failure tests pass locally, and platform-specific effects have been checked on the affected targets or explicitly recorded as unverified. Substantive bug fixes normally include a failing reproducer that passes after the fix.

Prioritize coverage of invariants and important workflows over a single coverage percentage. Avoid tests that simply mirror implementation or demand maintenance without protecting observable behavior. Track platform validation by revision and environment; passing an earlier version does not certify a later package.

The opt-in `apps/desktop` native dialog smoke (`npm run test:native-dialog`, after an embedded debug build) exercises real Tauri/WKWebView command delivery and recovery with scripted picker outcomes in temporary files. It covers native menu focus gaps and repeated Open cancellation/error/success followed by Preferences. This is separate from actual OS file-panel interaction; Finder and other-platform panel acceptance remain manual.
