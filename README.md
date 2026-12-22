# Caw & Check

**Learn the game. Outsmart the bird.**

Caw & Check is a playful, Duolingo-inspired chess learning game built in Rust.
The long-term product combines a custom opponent ladder from 100 to 1500, an
interactive chess tutor with an original crow coach, bite-sized lessons and a
full game review desk.

> **Current status: foundation preview.** This repository currently contains
> the responsive visual shell only. The board, coach quote, stats and analysis
> panel are static previews; chess rules, engine, bot profiles, lessons,
> dialogue and progression are not implemented yet.

## What is in this milestone

- Cargo workspace with the `caw-and-check` Leptos/WebAssembly application and
  the pure-Rust `caw-and-check-core` crate.
- Responsive play-screen shell: header, desktop navigation, mobile bottom nav,
  player strips, preview board, coach dock, analysis side panel and footer.
- The twelve chess-piece SVGs from **Sahne Chess & Checkers Pieces** vendored
  locally under their MIT No Attribution license.
- The user-provided `Untitled.png` shown uncropped in the side panel beside the
  board.
- Original theatrical crow coach artwork (`Rook`) and brand favicon.
- Self-hosted Fredoka and Nunito fonts so the page makes no third-party
  requests at runtime.
- Native asset/license tests plus `trunk build` browser-bundle verification.

## Prerequisites

- Rust toolchain (verified with Rust 1.100.1, edition 2024).
- The WebAssembly target:

  ```powershell
  rustup target add wasm32-unknown-unknown
  ```

- [Trunk](https://trunkrs.dev/) 0.22.3. Either install a release binary from
  the Trunk releases page or run:

  ```powershell
  cargo install trunk --locked
  ```

## Run locally

From the repository root (`chess_game/`):

```powershell
trunk serve
```

Then open <http://127.0.0.1:8080>. For auto-open:

```powershell
trunk serve --open
```

`Trunk.toml` binds to `127.0.0.1:8080` and watches `src`, `crates/chess-core/src`,
`styles`, `assets` and `index.html`.

## Build and test

```powershell
cargo test --workspace
trunk build
trunk build --release
```

Native tests cover the core piece mapping and the vendored asset/license
checks. `trunk build` compiles the browser binary for
`wasm32-unknown-unknown` and writes the deployable static site to `dist/`.

## Project layout

```text
crates/chess-core/      Pure-Rust piece identity, piece-set mapping, preview fixture
src/                    Leptos application shell
  components/           Header, nav, coach dock, side panel, icons
  board.rs              Static preview board renderer
styles/main.css         Design tokens and responsive layout
assets/
  pieces/sahne/         Vendored SVG chess set + MIT-0 LICENSE
  fonts/                Self-hosted Fredoka & Nunito + OFL texts
  coach/rook-crow.svg   Original crow coach artwork
  Untitled.png          Supplied analysis side-panel image
tests/                  Native asset and license checks
docs/ARCHITECTURE.md    Decisions, boundaries and next-milestone contracts
THIRD_PARTY_NOTICES.md  Third-party asset sources and licenses
```

See [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) for the reasoning behind the
workspace split, piece-set mapping, future history contract, and separation of
bot strength from character identity. Asset credits and license texts are in
[`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md) and beside each asset.

## Not implemented yet

- Legal move generation, check/checkmate detection, castling, en passant,
  promotion (planned: `shakmaty`).
- Custom engine and calibrated 100–1500 opponent profiles.
- Interactive board, clocks and game results.
- Move history, rewind/replay controls and move annotations.
- Interactive lessons, adaptive practice, XP, streak and rating persistence.
- Coach events, contextual dialogue, moods and later character-per-tier
  support.
- Backend, accounts or online play.

## Recommended next milestone

**Rules and history foundation:** add `shakmaty`, make the board interactive
with legal-move highlighting and promotion selection, and implement the
separate live-game and review-snapshot structures with navigation controls.
That unlocks reviewer mode and gives the engine milestone a correct game state
to plug into.
