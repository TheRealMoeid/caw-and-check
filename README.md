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

**Rules & History merged into `feature/foundation`; Engine Core milestone
implemented on `feat/engine-core` (unreleased, pending review).**

The repository currently contains a working two-sided local practice board,
its rules/history foundation, and a pure-Rust baseline engine core that is not
yet wired to the browser UI:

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
- **Implemented (Engine Core milestone):** pure-Rust
  `caw-and-check-engine-protocol` v1 (plain serializable requests, results,
  diagnostics, stop reasons and errors with request/generation/game/ply
  correlation; validated `LevelId` `1..=30` separate from `ProfileId`).
- **Implemented (Engine Core milestone):** pure-Rust `caw-and-check-engine`
  using only `caw-and-check-core` as its rules source: iterative-deepening
  alpha-beta/PVS, quiescence with check evasions, fixed 4 MiB transposition
  table budget with repetition-context-guarded score cutoffs, move ordering,
  classical tapered evaluation, optional claimable-draw handling in search,
  automatic draw/checkmate precedence, deterministic limits/cancellation and
  legal fallback move. Its root search never claims a draw or returns a claim
  action. It compiles for native and `wasm32-unknown-unknown` library targets.
- **Implemented (Engine Core milestone):** a registry containing only the
  unnumbered `preview-baseline` profile (no 30-level ladder, no NNUE, no
  threads/books/tablebases), core engine-support APIs (`MoveList`,
  `legal_moves_list`, `play_generated`, `position_key`, `pieces`,
  `Game::positions`), native engine unit/integration tests, a native benchmark
  binary and ADR-0008.
- **Implemented:** native tests for rules, history, draws, review, the play
  controller, engine core, protocol and vendored assets, plus formatting, lint,
  strict Rustdoc, Wasm target checks and debug/release Trunk build checks.
- **Not implemented yet:** browser-worker execution or any computer-opponent UI
  (the app does not depend on the engine/protocol yet), the numbered 30-level
  ladder or profile calibration, draw claims by intended move, complete
  dead-position detection beyond insufficient material, clocks, draw
  offers/resignation, lessons, coach dialogue, XP/streak/rating progression,
  browser persistence, accounts or online play. Learn and Review navigation
  items remain disabled and labelled as later milestones.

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
| Engine protocol | `caw-and-check-engine-protocol` + `serde` 1.0.230 (`serde_json` 1.0.157 in tests) |
| Engine core | `caw-and-check-engine` (pure Rust; no Leptos/DOM/browser APIs) |
| Runtime helper | `console_error_panic_hook` 0.1.7 |
| Styling | Hand-authored responsive CSS in `styles/main.css`; no CSS framework |
| Assets | Vendored SVG pieces, original SVG artwork, self-hosted TTF fonts, PNG |
| Testing | `cargo test`, `cargo fmt`, `cargo clippy`, `cargo doc`, `trunk build` |

The app crate never depends on `shakmaty` directly; rules, notation, history
and draw results arrive through core types. The engine crates depend only on
core, the protocol crate and serialization; the app does not depend on them
until the separate browser-worker milestone. RustyNNUE is research/reference
only and is not integrated. See [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md),
the [ADRs](docs/decisions/README.md) and [ADR-0008](docs/decisions/0008-engine-core-protocol-and-profile-boundaries.md).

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
  tablet and mobile widths.

## Installation

Clone the public repository and enter its root:

```powershell
git clone https://github.com/TheRealMoeid/caw-and-check.git
cd caw-and-check
```

Then add the WebAssembly target and install Trunk as shown under
[Prerequisites](#prerequisites). No Node.js or package-manager install step is
required to build or run the app.

## Run Locally

From the repository root:

```powershell
trunk serve
```

Open <http://127.0.0.1:8080>. Use `trunk serve --open` to launch the browser
automatically. `Trunk.toml` binds to `127.0.0.1:8080` and watches `src`,
`crates/chess-core/src`, `styles`, `assets`, `index.html`, `LICENSE` and
`THIRD_PARTY_NOTICES.md`.

The app is client-only: there is no API server, database, account system or
environment file to configure. Games live in memory only and are lost on reload.

## Testing and Verification

Run the standard checks from the repository root:

```powershell
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
$env:RUSTDOCFLAGS = "-D warnings"
cargo doc --workspace --no-deps
cargo check --target wasm32-unknown-unknown -p caw-and-check-engine-protocol -p caw-and-check-engine --lib
trunk build
trunk build --release

# Optional native engine benchmark (development/calibration only)
cargo run --release -p caw-and-check-engine --bin engine-bench
```

At the Engine Core milestone, `cargo test --workspace` reports
**90 passed, 0 failed**: 10 app unit tests (8 `PlayState` controller tests and 2
board keyboard/roving-tabindex helper tests), 6 asset/license integration
tests, 8 core unit tests, 12 rules integration tests, 13 history/draw
integration tests, 4 protocol tests, 18 engine unit tests, 19 engine
integration tests and 0 doc tests. The engine/protocol libraries also pass
`cargo check --target wasm32-unknown-unknown`, and the native release benchmark
is documented in [ADR-0008](docs/decisions/0008-engine-core-protocol-and-profile-boundaries.md).
The app UI did not change in this milestone; the last browser verification was
at Rules & History against a local static server at desktop 1440 × 1100,
tablet 820 × 1100, mobile 390 × 844 and minimum-width 320 × 844, covering
single-Tab-stop board focus order, arrow-key focus and active-tab-stop
movement, Enter/Space activation, promotion Escape/Cancel focus restoration,
promotion selection, checkmate king highlighting, read-only review, takeback
confirmation/unrated marking, new-game reset, threefold draw claim, About &
licenses modal open/Escape/close, and no horizontal overflow. Debug and release
Trunk builds were re-run for this milestone. The manual checklist and test
categories are documented in [`docs/TESTING.md`](docs/TESTING.md).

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
