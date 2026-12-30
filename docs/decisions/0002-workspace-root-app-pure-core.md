# ADR-0002: Workspace Root Application Plus Pure Core Crate

- **Status:** Accepted (core dependency set later extended by ADR-0006; engine/protocol workspace crates added by ADR-0008)
- **Date:** 2026-12-22
- **Deciders:** Project owner

## Context

Trunk expects a browser app entry point (`index.html`) at the directory where
it runs, while future chess logic (rules, move generation, history snapshots,
engine profiles, lessons) should be pure Rust that can be tested natively and
without UI or browser dependencies. The project also needs to remain maintainable
and avoid scaffolding empty crates for work not yet started.

## Decision

- Make the repository root both the **Cargo workspace root** and the
  **`caw-and-check` application package** (`src/lib.rs`, `src/main.rs`,
  `Cargo.toml`). `Trunk.toml` target is `index.html` at the root.
- Put the pure domain layer in workspace member
  **`crates/chess-core`**, package name **`caw-and-check-core`**, with no
  external dependencies and no Leptos/DOM/WebAssembly references.
- Declare shared workspace package metadata (`version = "0.1.0"`,
  `edition = "2024"`, and the project license recorded in
  [ADR-0004](0004-licensing.md)) at the workspace root.
- Do **not** scaffold placeholder crates for engine, curriculum or coach work;
  add crates only when their first real functionality arrives.

## Consequences

### Positive

- `trunk serve` and `trunk build` work directly from the repository root with
  no extra `--config` path or nested working directory.
- `cargo test --workspace` tests the pure core natively and quickly; UI code
  can also compile for native test targets because `mount()` is gated to
  `wasm32`.
- The core crate is enforced to stay free of UI dependencies, making future
  engine/rules code portable and deterministic to test.
- No maintenance cost for empty placeholder crates.

### Negative and risks

- The root package is both workspace root and application package, which can
  confuse contributors expecting a virtual workspace; documented in
  `docs/PROJECT_STRUCTURE.md`.
- Adding future crates requires a deliberate placement decision; significant
  ones need an ADR.

## Alternatives Considered

- **Virtual workspace with `apps/web` and `crates/*`:** rejected for the
  foundation because Trunk's default root entry is simpler at the repository
  root; can be revisited if multiple frontends appear.
- **Single monolithic crate:** rejected because mixing pure rules/history logic
  with Leptos/DOM code couples tests to the UI and weakens boundaries.
- **Scaffolding all future crates now:** rejected to avoid empty modules and
  misleading documentation; structure should reflect implemented features.

## References

- [`../../Cargo.toml`](../../Cargo.toml)
- [`../../crates/chess-core/Cargo.toml`](../../crates/chess-core/Cargo.toml)
- [`../PROJECT_STRUCTURE.md`](../PROJECT_STRUCTURE.md)
