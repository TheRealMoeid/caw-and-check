# Caw & Check

**Learn the game. Outsmart the bird.**

Caw & Check is an open-source chess learning game for the browser, built
entirely in Rust and compiled to WebAssembly. Its long-term goal is to pair a
custom 30-level opponent ladder (with Level 30 aiming at a genuine
Grandmaster-level challenge) and a full game-review desk with bite-sized
interactive lessons and one opinionated crow coach, **Rook**.

Caw & Check is an original project and is not affiliated with or endorsed by
Duolingo or any other chess or learning product.

## Current Status

**Engine Core is merged into `feature/foundation` through PR #3 (merge commit
`2cb73465ef7c0c0b2243fd09aad3f3abed1b9818`). Engine Browser Gates 1 and 2 are
merged into `feature/foundation` through PR #4 (merge commit
`9d67ff1cf2e30eeddb2efe93bf23cb102106df4f`); the full Engine Browser milestone
is not complete.**

The repository currently contains a working two-sided local practice board,
its rules/history foundation, a pure-Rust baseline engine core, and the
first two Engine Browser gates: separate worker packaging and a versioned
browser transport contract. The app depends on the protocol and wire crates
but not on `caw-and-check-engine`; the worker does not execute engine search
yet:

- **Implemented:** a responsive play screen rendered with Leptos client-side
  rendering and WebAssembly — header, local-practice actions, player strips,
  interactive board, status and action controls, coach card, analysis side
  panel, move history, FEN display, footer and fixed mobile navigation.
- **Implemented:** legal standard-chess play for both sides: legal-move
  highlighting, captures, castling, en passant, a focus-managed Q/R/B/N
  promotion modal built on native `<dialog>`, check/checkmate/stalemate
  detection (with the checked king highlighted in both check and checkmate),
  SAN and FEN through `shakmaty 0.31.0` behind the pure-Rust
  `caw-and-check-core` crate.
- **Implemented:** keyboard-accessible board navigation using a single Tab stop
  and roving `tabindex`: arrow keys move focus and update the active square,
  Enter/Space activate the focused square, and active focus stays consistent
  after moves, review navigation, promotion handling and new-game resets.
- **Implemented:** real move history with one immutable snapshot per ply;
  first/previous/next/latest navigation and clickable move-list entries; the
  review cursor is read-only and never changes the live game.
- **Implemented:** draw handling — stalemate, Shakmaty's insufficient-material
  test, fivefold repetition and the 75-move rule end the game automatically;
  threefold repetition and the 50-move rule are offered as explicit claim
  buttons for the current position; checkmate takes precedence over the
  75-move rule. Draw claims based on a declared intended move are not
  implemented.
- **Implemented:** explicit takeback and new-game confirmations. A takeback
  truncates live history, restores the previous position and marks the game as
  **unrated practice**; new game resets the board, history and that flag.
- **Implemented:** accessible native `<dialog>` modals for About & licenses,
  takeback/new-game confirmations and pawn promotion; the promotion modal has
  an accessible name and description, traps focus within its choices, cancels
  with Escape or Cancel and restores focus to the destination square. The About
  dialog embeds and copies the canonical `LICENSE` and
  `THIRD_PARTY_NOTICES.md` into `dist/`.
- **Implemented (Engine Core, merged):** pure-Rust
  `caw-and-check-engine-protocol` v1 (plain serializable requests, results,
  diagnostics, stop reasons and errors with request/generation/game/ply
  correlation; validated `LevelId` `1..=30` separate from `ProfileId`).
- **Implemented (Engine Core, merged):** pure-Rust `caw-and-check-engine`
  using only `caw-and-check-core` as its rules source: iterative-deepening
  alpha-beta/PVS, quiescence with check evasions, fixed 4 MiB transposition
  table budget with repetition-context-guarded score cutoffs, move ordering,
  classical tapered evaluation, optional claimable-draw handling in search,
  automatic draw/checkmate precedence, deterministic limits/cancellation and
  legal fallback move. Its root search never claims a draw or returns a claim
  action. It compiles for native and `wasm32-unknown-unknown` library targets.
- **Implemented (Engine Core, merged):** a registry containing only the
  unnumbered `preview-baseline` profile (no 30-level ladder, no NNUE, no
  threads/books/tablebases), core engine-support APIs (`MoveList`,
  `legal_moves_list`, `play_generated`, `position_key`, `pieces`,
  `Game::positions`), native engine unit/integration tests, a native benchmark
  binary and ADR-0008.
- **Implemented (Engine Browser Gates 1–2):** a separate lazy-loaded dedicated
  module Web Worker package, `caw-and-check-engine-worker`, emitted by Trunk
  as `engine_worker_loader.js`, `engine_worker.js` and
  `engine_worker_bg.wasm`. It sends a typed `Ready` handshake and rejects
  unsupported messages; production builds answer a search request with
  `unsupported_message` because engine search is not implemented in the
  worker yet.
- **Implemented (Engine Browser Gates 1–2):** `caw-and-check-engine-wire`
  with a versioned transport envelope (`WIRE_VERSION = 1`) around protocol v1,
  a `wasm32`-only Rust/JavaScript codec that serializes large integer types as
  `BigInt` and uses structured clone rather than JSON, and feature-gated
  synthetic transport-probe fixtures that are excluded from production bundles.
- **Implemented (Engine Browser Gates 1–2):** the app's browser worker
  service (`src/engine/worker.rs`) lazily creates at most one dedicated module
  Worker, waits for its typed ready handshake and tracks failure/disposal.
  It consumes protocol and wire types; it is not yet connected to `PlayState`
  or any UI.
- **Implemented:** native tests for rules, history, draws, review, the play
  controller, engine core, protocol, wire envelope and vendored assets, plus
  formatting, lint, strict Rustdoc, Wasm target checks and debug/release Trunk
  build checks. A development-only Playwright harness in `tests/browser/`
  verifies worker packaging and BigInt transport against debug and release
  artifacts.
- **Not implemented yet:** engine search execution inside the worker,
  `ComputerSession`, the preview computer opponent, PlayState/UI integration,
  pair-takeback integration, the numbered 30-level ladder or profile
  calibration, draw claims by intended move, complete dead-position detection
  beyond insufficient material, clocks, draw offers/resignation, lessons,
  coach dialogue, XP/streak/rating progression, browser persistence, accounts
  or online play. Physical Android performance tests have not been run; the
  Samsung Galaxy A52s 5G has not been tested for this milestone. Learn and
  Review navigation items remain disabled and labelled as later milestones.

See [`docs/ROADMAP.md`](docs/ROADMAP.md) for milestone status and scope.

## Goals

- Make learning chess playful, clear and approachable for beginners.
- Offer a gradual 30-level opponent ladder with distinct, calibrated profiles
  and a long-term Level 30 Grandmaster-level challenge ambition (planned; not
  implemented). Any Caw ratings are internal strength hypotheses only and are
  never displayed as verified or FIDE ratings.
- Keep chess strength separate from the coach's character and voice so more
  characters can be introduced later without touching the engine. One crow
  coach, Rook, is planned initially; the protocol/profile model already has no
  character data, while roster mapping and dialogue remain future work.
- Keep the live game authoritative and review read-only and separate
  (implemented for local play; bot/coach separation remains a design contract).
- Stay a client-side, offline-friendly browser app with no runtime third-party
  network requests and no backend for v1.

## Technology Stack

| Area | Choice |
| --- | --- |
| Language | Rust 1.100.1 verified (edition 2024) |
| UI | Leptos 0.8.23 with client-side rendering (`csr`) |
| Browser target | `wasm32-unknown-unknown` |
| Build and dev server | Trunk 0.22.3 |
| Chess rules | `shakmaty` 0.31.0, used only inside `caw-and-check-core` |
| Engine protocol and wire | `caw-and-check-engine-protocol` + `caw-and-check-engine-wire` (`serde` 1.0.230; `serde_json` 1.0.157 in tests) |
| Browser wire codec | `serde-wasm-bindgen` 0.6.5 + `wasm-bindgen` 0.2.130 on `wasm32` (64-bit integers as `BigInt`) |
| Engine core | `caw-and-check-engine` (pure Rust; no Leptos/DOM/browser APIs) |
| Engine worker | `caw-and-check-engine-worker` (dedicated Web Worker entry with typed ready handshake; no search handler yet) |
| Runtime helper | `console_error_panic_hook` 0.1.7 (app and `wasm32` worker) |
| Styling | Hand-authored responsive CSS in `styles/main.css`; no CSS framework |
| Assets | Vendored SVG pieces, original SVG artwork, self-hosted TTF fonts, PNG |
| Testing | `cargo test`, `cargo fmt`, `cargo clippy`, `cargo doc`, `trunk build`; dev-only Playwright harness via `npm ci` / `npm test` in `tests/browser/`; GitHub Actions CI in `.github/workflows/ci.yml` |

The app crate never depends on `shakmaty` directly; rules, notation, history
and draw results arrive through core types. On `wasm32` the app depends on the
protocol and wire types plus browser bindings, but it does not depend on
`caw-and-check-engine`. The engine crate depends on core, the protocol crate
and serialization; the wire crate depends on the protocol crate and
serialization; the worker crate depends on the protocol and wire crates and
browser bindings on `wasm32` (not on the engine yet). RustyNNUE is
research/reference only and is not integrated. See
[`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md), the
[ADRs](docs/decisions/README.md),
[ADR-0008](docs/decisions/0008-engine-core-protocol-and-profile-boundaries.md)
and
[ADR-0009](docs/decisions/0009-browser-worker-and-bigint-transport.md).

## Prerequisites

- Rust 1.100.1 or a compatible toolchain with Cargo. The project uses edition
  2024, which requires Rust 1.85 or newer.
- The WebAssembly target:

  ```powershell
  rustup target add wasm32-unknown-unknown
  ```

- [Trunk](https://trunkrs.dev/) 0.22.3. Install the release binary from the
  [Trunk releases page](https://github.com/trunk-rs/trunk/releases/tag/v0.22.3)
  or run:

  ```powershell
  cargo install trunk --locked --version 0.22.3
  ```

- A modern browser. Foundation verification used Microsoft Edge 159; Rules &
  History verification used a Playwright-controlled Chromium browser at desktop,
  tablet and mobile widths. Engine Browser Gates 1–2 used Playwright-managed
  Chromium, Playwright-managed Firefox and installed Microsoft Edge
  159.0.4402.78; installed Google Chrome was unavailable and was not tested, and
  the Samsung Galaxy A52s 5G has not been tested for this milestone.
- Optional, for the development-only browser harness only: Node.js (24.22.3
  used for the recorded local verification; CI pins 24.24.0) with the locked
  `tests/browser/` package installed via `npm ci`. Node.js is not required to
  build or run the app.

## Installation

Clone the public repository and enter its root:

```powershell
git clone https://github.com/TheRealMoeid/caw-and-check.git
cd caw-and-check
```

Then add the WebAssembly target and install Trunk as shown under
[Prerequisites](#prerequisites). No Node.js or package-manager install step is
required to build or run the app; Node.js is needed only to run the optional
development-only browser harness.

## Run Locally

From the repository root:

```powershell
trunk serve
```

Open <http://127.0.0.1:8080>. Use `trunk serve --open` to launch the browser
automatically. `Trunk.toml` binds to `127.0.0.1:8080` and watches `src`,
`crates/chess-core/src`, `crates/engine-protocol/src`,
`crates/engine-wire/src`, `crates/engine-worker/src`, the protocol, wire and
worker `Cargo.toml` files, `Cargo.toml`, `Cargo.lock`, `styles`, `assets`,
`index.html`, `LICENSE` and `THIRD_PARTY_NOTICES.md`.

The app is client-only: there is no API server, database, account system or
environment file to configure. Games live in memory only and are lost on reload.

## Testing and Verification

Run the standard checks from the repository root:

```powershell
cargo fmt --all -- --check
cargo test --workspace
cargo check -p caw-and-check --features transport-probe
cargo clippy --workspace --all-targets -- -D warnings
$env:RUSTDOCFLAGS = "-D warnings"
cargo doc --workspace --no-deps
cargo check --target wasm32-unknown-unknown -p caw-and-check-engine-protocol -p caw-and-check-engine --lib
cargo check --target wasm32-unknown-unknown -p caw-and-check-engine-wire --lib
cargo check --target wasm32-unknown-unknown -p caw-and-check-engine-worker --bin engine_worker
trunk build
trunk build --release
trunk build tests/browser/fixtures/transport_probe.html --dist dist-test
trunk build tests/browser/fixtures/transport_probe.html --dist dist-test --release

# Optional native engine benchmark (development/calibration only)
cargo run --release -p caw-and-check-engine --bin engine-bench
```

With `transport-probe` enabled, the wire/worker Wasm checks use
`cargo check --target wasm32-unknown-unknown -p caw-and-check-engine-wire --features transport-probe --lib`
and
`cargo check --target wasm32-unknown-unknown -p caw-and-check-engine-worker --bin engine_worker --features transport-probe`.
For the development-only browser harness (from `tests/browser/`), install the
locked dependencies with `npm ci`, build the debug production and probe fixture
artifacts, run `npm test` with `serve-dist.mjs` serving `dist/` and `dist-test/`,
then repeat after the release production and probe builds. Full commands and
coverage are in [`docs/TESTING.md`](docs/TESTING.md).

GitHub Actions CI is configured in
[`.github/workflows/ci.yml`](.github/workflows/ci.yml) for pull requests
targeting `feature/foundation` and pushes to `feature/foundation` and
`ci/github-actions`. Its `rust-quality` job runs the Rust checks and strict
Rustdoc; its `wasm-browser` job runs the Wasm and Trunk checks and Playwright
with managed Chromium and Firefox against debug and release artifacts. CI does
not replace manual browser checks or physical-device verification; browsers,
scope and local reproduction are documented in
[`docs/TESTING.md`](docs/TESTING.md#github-actions-ci).

At Engine Browser Gates 1–2, `cargo test --workspace` reports **93 passed, 0
failed**: 10 app unit tests (8 `PlayState` controller tests and 2 board
keyboard/roving-tabindex helper tests), 6 asset/license integration tests, 8
core unit tests, 12 rules integration tests, 13 history/draw integration
tests, 4 protocol tests, 3 wire-envelope tests, 18 engine unit tests, 19
engine integration tests and 0 doc tests. `cargo check -p caw-and-check
--features transport-probe` passes natively, and the engine, protocol, wire
and worker crates pass their `wasm32-unknown-unknown` checks with the probe
feature both disabled and enabled as applicable. The native release benchmark
is documented in
[ADR-0008](docs/decisions/0008-engine-core-protocol-and-profile-boundaries.md).

Browser verification for Engine Browser Gates 1–2 ran 6 Playwright tests
against 3 browser projects — Playwright-managed Chromium, Playwright-managed
Firefox and installed Microsoft Edge 159.0.4402.78 — with **18 passed** against
debug Trunk artifacts and **18 passed** against release Trunk artifacts.
Installed Google Chrome was unavailable and was not tested. The Samsung Galaxy
A52s 5G has not been tested for this milestone. These tests cover lazy worker
packaging, root deployment/MIME/cache-relevant assets, production absence of
probe code, typed `Ready`, and `BigInt` transport boundaries; they do not test
a computer opponent. The last full UI browser verification remains Rules &
History at desktop 1440 × 1100, tablet 820 × 1100, mobile 390 × 844 and
minimum-width 320 × 844. The GitHub Actions workflow is configured to run the
six browser tests only with Playwright-managed Chromium and Firefox (12 per
artifact set) and does not use the optional installed Chrome or Edge channels.
See [`docs/TESTING.md`](docs/TESTING.md).

## Production Build

```powershell
trunk build --release
```

Trunk compiles the Rust browser binary for `wasm32-unknown-unknown` in release
mode and writes a static site to `dist/`, including hashed app Wasm, JavaScript
and CSS bundles, copied assets under `dist/assets/`, and copied `LICENSE` and
`THIRD_PARTY_NOTICES.md` files. Serve the contents of `dist/` from a static host
at the site root; there is no server-side runtime. `dist/` and `target/` are
generated and ignored by Git.

Trunk 0.22.3 emits the dedicated engine worker under stable, unhashed names:

- `dist/engine_worker_loader.js` — module Worker loader shim
- `dist/engine_worker.js` — wasm-bindgen JavaScript wrapper
- `dist/engine_worker_bg.wasm` — worker WebAssembly module

Because these filenames do not change between releases, a production host must
revalidate them on every fetch (for example `Cache-Control: no-cache` with
`ETag`/`Last-Modified`, or `no-store`) rather than serving them as immutable or
with long-lived `max-age`. Hashed app assets (`caw-and-check-<hash>.js`,
`caw-and-check-<hash>_bg.wasm`, and the hashed stylesheet) may use long-lived
immutable caching. The host must serve `.js` as a JavaScript MIME type and
`.wasm` as `application/wasm`. Root deployment only is supported and verified;
subpath deployment is not claimed, and no COOP/COEP headers or SharedArrayBuffer
support are required for the Worker transport.

## Documentation

| Document | Purpose |
| --- | --- |
| [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) | Architecture, crate responsibilities, dependencies, data flow, engine boundaries and design decisions |
| [`docs/PROJECT_STRUCTURE.md`](docs/PROJECT_STRUCTURE.md) | Directory and module map |
| [`docs/ROADMAP.md`](docs/ROADMAP.md) | Completed, current, planned and blocked milestones |
| [`docs/TESTING.md`](docs/TESTING.md) | Test categories, commands and browser verification procedure |
| [`docs/decisions/`](docs/decisions/README.md) | Architecture Decision Records (ADRs) |
| [`CONTRIBUTING.md`](CONTRIBUTING.md) | Development setup, conventions, testing requirements and contribution workflow |
| [`CHANGELOG.md`](CHANGELOG.md) | Meaningful changes per milestone |
| [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md) | Third-party assets, dependencies, versions, licenses and attribution |
| [`LICENSE`](LICENSE) | GNU GPL v3.0-or-later license for original project work |

Rust API documentation can be generated locally with:

```powershell
$env:RUSTDOCFLAGS = "-D warnings"
cargo doc --workspace --no-deps
cargo doc --workspace --no-deps --open
```

## Licensing

Original Caw & Check source code, documentation and original artwork (the Rook
crow coach, favicon and inline UI icons) are released under the **GNU General
Public License, version 3 or later (GPL-3.0-or-later)**, copyright 2026 Moeid
Ghiady; see [`LICENSE`](LICENSE) for the full license text and notice.
Third-party dependencies and assets are **not** relicensed and remain under
their own licenses — including `shakmaty` 0.31.0 (GPL-3.0-or-later), the Sahne
chess-piece SVGs (MIT No Attribution) and the Fredoka and Nunito fonts (SIL
Open Font License 1.1). Their sources, versions/commits, licenses and
attribution requirements are listed in
[`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md), with asset license texts
stored beside the asset files. The canonical `LICENSE` and
`THIRD_PARTY_NOTICES.md` are also embedded in the in-app About & licenses
dialog.

The supplied `assets/Untitled.png` analysis image is **excluded** from the
project's GPL-3.0-or-later license; ownership and licensing are unchanged. See
[`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md#user-provided-analysis-image).
