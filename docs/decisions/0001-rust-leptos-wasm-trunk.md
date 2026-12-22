# ADR-0001: Rust, Leptos CSR, WebAssembly and Trunk for a Client-Only Browser App

- **Status:** Accepted
- **Date:** 2026-12-22
- **Deciders:** Project owner

## Context

Caw & Check is a browser-based chess learning game intended to run without a
backend, accounts or server-side logic in v1. The project is required to be
an all-Rust application using Leptos and WebAssembly, built and served locally
with Trunk, while keeping future chess logic testable outside the browser.

By the foundation milestone, the current stable Leptos release line was
`0.8.23` (with `0.9.0-rc2` still pre-release), and Trunk `0.22.3` was the
latest stable release.

## Decision

- Implement the browser UI with **Leptos `0.8.23`** using the `csr` feature
  (client-side rendering only). No server functions, SSR or hydration are used.
- Compile to **WebAssembly** for the `wasm32-unknown-unknown` target.
- Use **Trunk `0.22.3`** to compile the Wasm binary, run `wasm-bindgen`, copy
  local assets and serve the app on `127.0.0.1:8080`.
- Keep pure domain logic in a native-testable crate (`caw-and-check-core`) and
  guard `mount()` with `#[cfg(target_arch = "wasm32")]` so native tests and
  tooling build without a browser DOM.
- Verify with Rust 1.100.1 and edition 2024.

## Consequences

### Positive

- One Rust codebase spans UI and future chess logic.
- No server runtime, database, API or account infrastructure is needed for the
  static site.
- Trunk produces a deployable static `dist/` directory with hashed bundles;
  assets are local, so the app makes no third-party network requests at runtime.
- Native tests run quickly with `cargo test --workspace`, without a browser.

### Negative and risks

- The Wasm/JS bundle adds download and initialization cost compared with a
  small JavaScript page; performance should be monitored as features grow.
- Browser behaviour cannot be fully covered by native `cargo test`; manual (and
  later automated) browser verification is required for UI changes.
- Trunk dev builds emit a benign browser warning about the `integrity`
  attribute on preload links; release deployment behavior should be reviewed
  when hosting is chosen.
- Deploying `dist/` under a sub-path requires configuration; current assets
  assume serving from the site root.

## Alternatives Considered

- **Leptos SSR/hydration:** rejected for v1 because there is no backend and the
  product is intended to be a static, offline-friendly client app; SSR adds
  server runtime and deployment complexity.
- **Other Rust frontend frameworks (for example Yew or Sycamore):** not chosen
  because Leptos with Trunk and CSR satisfied the brief and gives fine-grained
  reactivity with a straightforward component model; the choice should be
  revisited only if a limitation appears.
- **TypeScript/JavaScript UI with Rust/Wasm engine:** rejected because the
  requirement is an all-Rust application and a single language keeps the
  codebase consistent.
- **Pre-release Leptos `0.9.0-rc2`:** rejected for the foundation; pinning to
  the stable `0.8.23` line reduces churn and surprises.

## References

- [`../../Cargo.toml`](../../Cargo.toml)
- [`../../Trunk.toml`](../../Trunk.toml)
- [`../ARCHITECTURE.md`](../ARCHITECTURE.md)
