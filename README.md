# ŒCAD

ŒCAD (Open ECAD) is an electrical CAD application for equipment systems around the scale of a car, targeting Linux, Windows and macOS.

The headless Rust engine supports electrical hierarchy, cables, pinned reusable revisions, transactional editing, structured routes, styles, guarded persistence and derived connection reports. The Tauri desktop prototype adds template-backed drawing sheets, shared editor tabs and inspectors, a detached searchable symbol library, symbol authoring and pin-to-pin wire placement/editing and revision-checked wire-list CSV export.

This is an early prototype. Coordinated overview/detail editing, manufacturer parts and Git UI remain incomplete. Current native verification is on macOS/aarch64; Linux and Windows execution remains pending.

## Start here

- [Documentation guide](docs/README.md): where requirements, contracts and evidence live.
- [Capability checklist](docs/implementation-checklist.md): what works and its verification limits.
- [Roadmap](docs/roadmap.md): remaining work in recommended delivery order.
- [Product scope](docs/product-scope.md): original requirements and end-to-end acceptance milestone.
- [Desktop setup and usage](docs/desktop-prototype.md).
- [Architecture](docs/architecture.md), [coding standards](docs/coding-standards.md) and [testing strategy](docs/testing-strategy.md).

## Local setup

The core requires Rust 1.97+, Cargo, rustfmt, Clippy and Git for isolated repository integration tests. Cache dependencies once with `cargo fetch --locked`; routine Cargo checks use `--offline --locked`. The desktop additionally requires Node 22.12+, local npm dependencies and the host platform’s Tauri prerequisites.

```sh
cargo xtask full
```

To launch the desktop:

```sh
cd apps/desktop
npm ci
npm run desktop
```

Startup opens an editable conveyor demonstration. File → New creates an empty, unsaved project with a template-backed schematic sheet. See [desktop setup](docs/desktop-prototype.md) for browser installation, native smoke checks and lifecycle limits.

## Working commands

| Command | Coverage |
| --- | --- |
| `cargo xtask ui-workflow "shared headers"` | Run browser workflows matching the quoted name fragment |
| `cargo xtask ui-smoke` | Frontend build and three representative Rust-backed browser workflows |
| `cargo xtask quick` | Core dependency boundaries, formatting, Clippy and workspace unit/integration/regression tests |
| `cargo xtask full` | Core boundaries, formatting, Clippy, all-target tests, doctests and rustdoc with warnings denied |
| `cargo xtask ui` | Bridge tests, frontend formatting/build and Chromium workflows using real Rust state |
| `cargo xtask desktop` | Frontend formatting/build and separate native-host Rust formatting, Clippy and tests |
| `cargo xtask scale` | Separate optimized, bounded headless scalability probe; results in `target/scale/latest.json` |
| `cargo doc --offline --locked --workspace --no-deps --open` | Generated Rust API documentation |

`full` does not include UI or native-host gates. No gate alone establishes cross-platform release support. See [verification profiles](docs/testing-strategy.md#local-check-profiles) for exact responsibilities.

Runnable examples are in [crates/ecad-adapters/examples](crates/ecad-adapters/examples), including `headless`, `conveyor`, `workspace`, `reports`, `shared_library` and `adoption`:

```sh
cargo run --offline --locked -p ecad-adapters --example conveyor
```

## Source boundaries

```text
crates/ecad-domain/    Typed electrical/drawing models and validation
crates/ecad-app/       Commands, sessions, undo/redo and storage contracts
crates/ecad-adapters/  Explicit disk schemas, file IO, fixtures and examples
crates/ecad-bridge/    Revisioned DTOs, projections and guarded desktop controller
apps/desktop/         TypeScript/SVG frontend and separate Tauri host
xtask/                Portable local checks and dependency-boundary enforcement
docs/                 Requirements, current status, roadmap and decisions
```

The domain has no dependencies; the application depends only on the domain. UI preferences, previews and caches are separate from authoritative project/library data. Save, library publication, project adoption and future Git commits remain distinct operations. Detailed invariants and persistence limits are in [architecture](docs/architecture.md).
