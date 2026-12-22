# Caw & Check

**Learn the game. Outsmart the bird.**

Caw & Check is an open-source chess learning game for the browser, built
entirely in Rust and compiled to WebAssembly. Its long-term goal is to pair a
custom opponent ladder (100–1500) and a full game-review desk with bite-sized
interactive lessons and one opinionated crow coach, **Rook**.

Caw & Check is an original project and is not affiliated with or endorsed by
Duolingo or any other chess or learning product.

## Current Status

**Foundation milestone complete (`0.1.0`, pre-release preview).**

The repository currently contains the visual foundation and its documentation
only:

- **Implemented:** a responsive play-screen shell rendered with Leptos
  client-side rendering and WebAssembly — header, desktop navigation, mobile
  bottom navigation, player strips, static preview board, coach introduction,
  analysis side panel, move-history placeholder and footer.
- **Implemented:** a Cargo workspace with the pure-Rust
  `caw-and-check-core` crate behind the `caw-and-check` application.
- **Implemented:** all twelve chess pieces from the vendored Sahne SVG set,
  mapped through a piece-set abstraction; an original Rook crow SVG and
  favicon; self-hosted Fredoka and Nunito fonts with their license texts.
- **Implemented:** the supplied `Untitled.png` analysis image, displayed
  uncropped in the side panel beside the board on desktop and below the board
  on narrow screens.
- **Implemented:** native tests for piece/path mapping, the static preview
  fixture and vendored assets, plus formatting, lint and build checks.
- **Not implemented yet:** chess rules and legal-move generation, an
  interactive board, game history or replay, bot/engine profiles, calibration,
  lessons, dialogue events, XP/streak/rating logic, persistence or online play.
  The board, ratings and coach text are intentionally static previews, and
  Learn/Review/replay controls are disabled.

See [`docs/ROADMAP.md`](docs/ROADMAP.md) for milestone status and scope.

## Goals

- Make learning chess playful, clear and approachable for beginners.
- Offer a gradual opponent ladder from 100 to 1500 with human-like,
  calibrated behavior (planned; not implemented).
- Keep chess strength separate from the coach's character and voice so more
  characters can be introduced later without touching the engine (design
  contract; not implemented).
- Keep the live game authoritative and game review read-only and separate
  (design contract; not implemented).
- Stay a client-side, offline-friendly browser app with no runtime
  third-party network requests and no backend for v1.

## Technology Stack

| Area | Choice |
| --- | --- |
| Language | Rust 1.100.1 verified (edition 2024) |
| UI | Leptos 0.8.23 with client-side rendering (`csr`) |
| Browser target | `wasm32-unknown-unknown` |
| Build and dev server | Trunk 0.22.3 |
| Runtime helper | `console_error_panic_hook` 0.1.7 |
| Styling | Hand-authored responsive CSS in `styles/main.css`; no CSS framework |
| Assets | Vendored SVG pieces, original SVG artwork, self-hosted TTF fonts, PNG |
| Testing | `cargo test`, `cargo fmt`, `cargo clippy`, `cargo doc`, `trunk build` |

`shakmaty` and an engine crate are planned for later milestones; neither is a
dependency today. See [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) and the
[ADRs](docs/decisions/README.md).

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

- A modern browser. Foundation verification used Microsoft Edge 159 at desktop,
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
`crates/chess-core/src`, `styles`, `assets` and `index.html`.

The app is client-only: there is no API server, database, account system or
environment file to configure.

## Testing and Verification

Run the standard checks from the repository root:

```powershell
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo doc --workspace --no-deps
trunk build
```

At the end of the foundation milestone, `cargo test --workspace` reports
**11 passed, 0 failed** (5 integration asset tests and 6 core unit tests).
Browser verification against `trunk serve` covers desktop, tablet and mobile
layouts: 64 squares, 32 pieces, 12 unique piece SVGs, no broken images, no
remote requests, loaded fonts, no horizontal overflow, correct side-panel
placement and an uncropped `Untitled.png`. The manual checklist and test
categories are documented in [`docs/TESTING.md`](docs/TESTING.md).

## Production Build

```powershell
trunk build --release
```

Trunk compiles the Rust browser binary for `wasm32-unknown-unknown` in release
mode and writes a static site to `dist/`, including hashed Wasm, JavaScript and
CSS bundles plus copied files under `dist/assets/`. Serve the contents of
`dist/` from a static host at the site root; there is no server-side runtime.
`dist/` and `target/` are generated and ignored by Git.

## Documentation

| Document | Purpose |
| --- | --- |
| [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) | Architecture, crate responsibilities, dependencies, data flow and design decisions |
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
cargo doc --workspace --no-deps
cargo doc --workspace --no-deps --open
```

## Licensing

Original Caw & Check source code, documentation and original artwork (the Rook
crow coach, favicon and inline UI icons) are released under the **GNU General
Public License, version 3 or later (GPL-3.0-or-later)**, copyright 2026 Moeid
Ghiady; see [`LICENSE`](LICENSE) for the full license text and notice.
Third-party dependencies and assets are **not** relicensed and remain under
their own licenses — including the Sahne chess-piece SVGs (MIT No Attribution)
and the Fredoka and Nunito fonts (SIL Open Font License 1.1). Their sources,
versions/commits, licenses and attribution requirements are listed in
[`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md), with license texts stored
beside the asset files.

`shakmaty` is not a dependency yet, but GPL-3.0-or-later aligns the project with
its planned use in the rules and history milestone.

The supplied `assets/Untitled.png` analysis image is **excluded** from the
project's GPL-3.0-or-later license; ownership and licensing are unchanged. See
[`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md#user-provided-analysis-image).
