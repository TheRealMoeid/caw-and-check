# Testing and Verification

This document explains how Caw & Check is tested today, the exact commands to
reproduce those checks, and what is not yet covered. Update it whenever tests
or verification procedures change.

## Test Categories

| Category | What it checks | Where |
| --- | --- | --- |
| Core unit tests | Piece-set path mapping is unique for all 12 pieces, paths are local `.svg` paths, display names are readable, the starting fixture has 32 pieces in correct key squares and empty middle ranks | `crates/chess-core/src/pieces.rs`, `crates/chess-core/src/preview.rs` |
| Integration asset tests | All 12 Sahne SVGs exist with original `viewBox="0 0 100 100"` and no remote references; MIT-0 license is preserved; `Untitled.png` is a real PNG with 517 × 609 dimensions; shell assets exist and are non-empty; runtime sources (`src/`, `styles/`) contain no `http://` or `https://` URLs | `tests/foundation_assets.rs` |
| Format check | Rust code matches `rustfmt` | `cargo fmt --all -- --check` |
| Lint check | Workspace has no warnings under Clippy across all targets | `cargo clippy --workspace --all-targets -- -D warnings` |
| Documentation build | Public Rust API docs build without dependency docs and without missing-docs warnings | `cargo doc --workspace --no-deps` |
| Browser bundle builds | Trunk compiles the Wasm app and produces a loadable static bundle in debug and release modes | `trunk build`, `trunk build --release` |
| Manual browser verification | Layout, asset loading, fonts, responsive behaviour, interactive states and console/network health in a real browser | Checklist below |

There are no engine, rules, history, persistence or automated browser tests
yet because those features do not exist. When pure chess logic is added, it
belongs in native unit/integration tests; UI interactions should add automated
tests where practical.

## Prerequisites

- Rust 1.100.1 verified (edition 2024 requires Rust 1.85+).
- `wasm32-unknown-unknown` target installed.
- Trunk 0.22.3.
- A modern browser for manual checks (foundation verification used Microsoft
  Edge 159 on Windows).

```powershell
rustup target add wasm32-unknown-unknown
trunk --version
```

## Exact Commands

Run all of these from the repository root in PowerShell:

```powershell
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo doc --workspace --no-deps
trunk build
trunk build --release
```

Optional focused commands:

```powershell
# Only the pure domain crate tests
cargo test -p caw-and-check-core

# Only the vendored-asset integration tests
cargo test -p caw-and-check --test foundation_assets

# Open generated Rust API docs after building them
cargo doc --workspace --no-deps --open
```

`trunk build --release` optimizes the Wasm bundle and writes the deployable
site to `dist/`. Neither `target/` nor `dist/` is committed.

## Current Results (Foundation Milestone)

Recorded on 2026-12-23 on Windows with Rust 1.100.1, Cargo 1.100.1, Trunk
0.22.3, Node.js v24.22.3 and Microsoft Edge 159:

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | Passed with no diff |
| `cargo test --workspace` | **11 passed, 0 failed** — 5 integration tests, 6 core unit tests, 0 app lib/bin/doc tests |
| `cargo clippy --workspace --all-targets -- -D warnings` | Passed, no warnings |
| `cargo doc --workspace --no-deps` | Passed |
| `trunk build` | Succeeded; wrote debug bundle to `dist/` |
| `trunk build --release` | Succeeded; wrote release bundle to `dist/` |

Browser verification was run against `trunk serve` at
<http://127.0.0.1:8080> using headless Edge via Chrome DevTools Protocol at
three viewport sizes: desktop **1440 × 1100**, tablet **820 × 1100** and mobile
**390 × 844** (device scale 2). All checks passed.

## Manual Browser Verification Checklist

Start the dev server:

```powershell
trunk serve --address 127.0.0.1 --port 8080
```

Open <http://127.0.0.1:8080> in a browser with developer tools available.

### Required checks

- [ ] **Title and shell copy:** page title is
      `Caw & Check — Learn the game. Outsmart the bird.`; the stage says
      `Your move.`; the preview badge and footer state that this is a
      foundation/visual preview.
- [ ] **Board:** exactly 64 squares and 32 pieces render in the starting
      position (Black at top, White at bottom, queens on d1/d8).
- [ ] **Piece assets:** the network panel shows 12 unique local files under
      `assets/pieces/sahne/` (`wb`, `wk`, `wn`, `wp`, `wq`, `wr`, `bb`, `bk`,
      `bn`, `bp`, `bq`, `br` as `.svg`); no piece image is broken.
- [ ] **Analysis image:** `assets/Untitled.png` loads at natural size
      517 × 609 and is rendered with matching aspect ratio; no cropping or
      fixed-height container distorts it.
- [ ] **Fonts:** Fredoka (brand, titles) and Nunito (body) load from
      `assets/fonts/` and no request goes to a third-party host.
- [ ] **Runtime locality:** all requests are to `127.0.0.1:8080` (or the host
      serving `dist/`); no remote URLs appear in `src/` or `styles/`.
- [ ] **Interactive state honesty:** Learn and Review navigation items are
      disabled; Play is marked active/`aria-current="page"`; all four replay
      buttons are disabled; the Moves panel shows `0 moves`.
- [ ] **Desktop layout (for example 1440 px wide):** primary navigation is
      visible in the header, mobile bottom nav is hidden, the analysis side
      column sits to the right of the board, and there is no horizontal
      overflow.
- [ ] **Tablet layout (for example 820 px wide):** primary nav is hidden,
      mobile bottom nav is visible, the analysis panel and Moves panel sit side
      by side below the board stage, and there is no horizontal overflow.
- [ ] **Mobile layout (for example 390 px wide, 320 px minimum):** single
      column, side panel below the board, no horizontal overflow. At the bottom
      of the page the footer text clears the fixed mobile navigation.
- [ ] **Accessibility smoke check:** keyboard Tab reveals the skip link and
      focus rings; the board is exposed as one labelled `role="img"` region;
      icons are hidden from assistive technology.
- [ ] **Console health:** no application errors or uncaught exceptions. Trunk
      dev builds may emit one browser warning that the `integrity` attribute on
      preload links is ignored; that warning comes from Trunk's generated
      preload markup and is benign.

### Known verification notes

- Use a hard reload or fresh tab after `trunk serve` rebuilds. If scrolling a
  mobile page before screenshotting, note that `html { scroll-behavior: smooth; }`
  can animate `window.scrollTo`; verification waits for scrolling to settle or
  uses instant scrolling.
- `trunk build --release` output is a static site; if verifying `dist/`
  directly, serve it over HTTP from its root rather than opening `index.html`
  via `file://`, because module/Wasm loading and root-relative asset paths
  require HTTP.

## Adding Tests in Later Milestones

- Pure logic (rules, move generation, history snapshots, evaluation, calibration
  helpers) belongs in `caw-and-check-core` or future pure crates and must have
  native unit tests.
- UI/browser behaviour should add automated tests where practical; until then,
  every UI change must document manual verification at desktop, tablet and
  mobile widths in its pull request.
- Every bug fix should add a regression test unless impossible; explain why in
  the pull request if not.
