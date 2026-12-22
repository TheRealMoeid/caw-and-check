# Project Structure

This document maps the repository's directories and modules as they exist at
the foundation milestone. For architectural reasoning and data flow see
[`ARCHITECTURE.md`](ARCHITECTURE.md).

## Repository Tree

```text
caw-and-check/                     # repository root (also the Cargo package root)
├─ .gitignore                      # ignores target/, dist/, .trunk/ and local tool files
├─ Cargo.toml                      # workspace + caw-and-check application package
├─ Cargo.lock                      # pinned dependency graph (committed)
├─ Trunk.toml                      # Trunk build/watch/serve configuration
├─ index.html                      # Trunk entry document; links CSS and copies assets
├─ LICENSE                         # GPL-3.0-or-later license for original project work
├─ README.md                       # project overview, status, setup and commands
├─ CHANGELOG.md                    # milestone-by-milestone change record
├─ CONTRIBUTING.md                 # setup, conventions, tests and contribution flow
├─ THIRD_PARTY_NOTICES.md          # third-party assets, dependencies and licenses
├─ assets/
│  ├─ Untitled.png                 # supplied analysis image (517 × 609, unmodified)
│  ├─ brand/
│  │  └─ favicon.svg               # original brand mark
│  ├─ coach/
│  │  └─ rook-crow.svg             # original Rook crow coach artwork
│  ├─ fonts/
│  │  ├─ fredoka/
│  │  │  ├─ Fredoka-Variable.ttf   # self-hosted variable font
│  │  │  └─ OFL.txt                # SIL Open Font License 1.1 text
│  │  └─ nunito/
│  │     ├─ Nunito-Variable.ttf    # self-hosted variable font
│  │     └─ OFL.txt                # SIL Open Font License 1.1 text
│  └─ pieces/
│     └─ sahne/
│        ├─ LICENSE                # upstream MIT-0 license (unmodified)
│        ├─ README.md              # provenance notes (source, commit, files)
│        ├─ bb.svg bk.svg bn.svg bp.svg bq.svg br.svg   # Black pieces
│        └─ wb.svg wk.svg wn.svg wp.svg wq.svg wr.svg   # White pieces
├─ crates/
│  └─ chess-core/                  # pure-Rust domain crate (no browser dependencies)
│     ├─ Cargo.toml
│     └─ src/
│        ├─ lib.rs                 # crate docs and module declarations
│        ├─ pieces.rs              # Piece, Color, PieceKind, PieceSet, asset paths
│        └─ preview.rs             # static starting-position fixture and its tests
├─ src/                            # caw-and-check Leptos application crate
│  ├─ main.rs                      # binary entry: panic hook + mount()
│  ├─ lib.rs                       # library entry, wasm32-only mount(), module exports
│  ├─ board.rs                     # static BoardPreview component
│  └─ components/
│     ├─ mod.rs                    # component module declarations
│     ├─ app.rs                    # App: page composition and shell copy
│     ├─ top_bar.rs                # TopBar, MobileNav, preview stat chips
│     ├─ side_panel.rs             # SidePanel: analysis image + moves/replay placeholder
│     ├─ coach_dock.rs             # CoachDock: static Rook introduction
│     └─ icons.rs                  # inline UI icon set used by components
├─ styles/
│  └─ main.css                     # tokens, font faces, layout, responsive rules
├─ tests/
│  └─ foundation_assets.rs         # integration checks on vendored assets and sources
└─ docs/
   ├─ ARCHITECTURE.md              # architecture, dependencies, data flow, decisions
   ├─ PROJECT_STRUCTURE.md         # this file
   ├─ ROADMAP.md                   # milestone status and sequencing
   ├─ TESTING.md                   # test categories, commands, verification procedure
   └─ decisions/
      ├─ README.md                 # ADR index
      ├─ 0001-rust-leptos-wasm-trunk.md
      ├─ 0002-workspace-root-app-pure-core.md
      ├─ 0003-vendored-assets-and-piece-set-mapping.md
      ├─ 0004-licensing.md
      └─ 0005-live-state-and-coach-decoupling.md
```

Generated and local-only paths (ignored by Git):

| Path | Produced by | Notes |
| --- | --- | --- |
| `target/` | Cargo | Native and Wasm build artifacts |
| `dist/` | `trunk build` / `trunk build --release` | Deployable static site |
| `.trunk/` | Trunk | Optional local Trunk cache/metadata |
| `.idea/`, `.vscode/`, `*.swp`, OS files | Local tools | Editor/OS artifacts |

## Module Responsibilities

### Workspace root — `caw-and-check`

The root `Cargo.toml` is both the Cargo workspace definition and the browser
application package. This keeps Trunk's default entry point (`index.html`) and
`cargo build --target wasm32-unknown-unknown` at the repository root.

| File | Responsibility |
| --- | --- |
| `src/main.rs` | Installs `console_error_panic_hook` and calls `caw_and_check::mount()`. Compiled as the `caw-and-check` binary. |
| `src/lib.rs` | Exposes `board`, `components`, `App` and `mount()`. `mount()` calls `leptos::mount::mount_to_body(App)` only on `wasm32`; native builds get a no-op so tests compile. |
| `src/board.rs` | `BoardPreview`: builds 64 square elements from `starting_position()`, requests piece SVGs via `Piece::asset_path`, adds rank/file coordinates and renders the board as one labelled image region. |
| `src/components/mod.rs` | Declares the component submodules. |
| `src/components/app.rs` | `App`: composes skip link, top bar, stage header, player strips, board, coach dock, side panel, footer and mobile navigation. |
| `src/components/top_bar.rs` | `TopBar` (brand, desktop nav, preview stat chips) and `MobileNav` (fixed bottom nav for ≤960 px). Learn/Review are disabled; Play is current. |
| `src/components/side_panel.rs` | `SidePanel`: renders the provided `Untitled.png`, intro caption, empty Moves panel and disabled replay controls. |
| `src/components/coach_dock.rs` | `CoachDock`: static Rook portrait, name, role label, quote and preview note. |
| `src/components/icons.rs` | `Icon`: inline decorative SVG glyphs for navigation, stats and controls. |
| `styles/main.css` | `@font-face` declarations, CSS custom properties, layout, components and breakpoints at 1200, 1080, 960, 720, 560 and 440 px, plus reduced-motion rules. |
| `index.html` | Trunk entry document: metadata, favicon link, CSS link declared with `data-trunk`, asset directory copy directive and `<noscript>` fallback. |

### Pure domain crate — `caw-and-check-core`

`crates/chess-core` has no external dependencies. It can be compiled and tested
with plain `cargo test -p caw-and-check-core`.

| File | Responsibility |
| --- | --- |
| `src/lib.rs` | Crate documentation and module declarations (`pieces`, `preview`). |
| `src/pieces.rs` | `Color`, `PieceKind`, `Piece`, `PieceSet`, `ACTIVE_PIECE_SET`, `all_pieces()`. `Piece::asset_path` turns piece identity plus a set into a local asset path. Includes unit tests for path mapping, local paths and display names. |
| `src/preview.rs` | `starting_position()` returns the static `[[Option<Piece>; 8]; 8]` array for the preview board (`board[rank][file]`, rank 0 = rank 1, file 0 = a-file). Includes fixture tests. **Not** a rules engine. |

### Assets, styles and tests

| Path | Responsibility |
| --- | --- |
| `assets/pieces/sahne/` | 12 vendored Sahne SVGs + upstream `LICENSE` (MIT-0) + `README.md` provenance notes. Referenced through `Piece::asset_path`. |
| `assets/fonts/` | Self-hosted Fredoka and Nunito variable fonts with their `OFL.txt` license texts; loaded by `@font-face` in `styles/main.css`. |
| `assets/coach/rook-crow.svg` | Original Rook character illustration used in the brand mark, player strip and coach dock. |
| `assets/brand/favicon.svg` | Original brand favicon referenced by `index.html`. |
| `assets/Untitled.png` | User-supplied analysis-panel image, copied unchanged. |
| `tests/foundation_assets.rs` | Integration tests: all 12 Sahne SVGs exist with original viewBox and no remote references; MIT-0 license retained; `Untitled.png` signature and 517 × 609 dimensions; shell assets exist; runtime sources contain no remote URLs. |

### Documentation

| Path | Responsibility |
| --- | --- |
| `README.md` | Entry point: goals, current status, stack, prerequisites, installation, local run, tests, production build, docs index, licensing. |
| `CHANGELOG.md` | Implemented changes by milestone/version. |
| `CONTRIBUTING.md` | Setup, conventions, testing and documentation requirements, PR workflow and contribution licensing. |
| `THIRD_PARTY_NOTICES.md` | Third-party assets and dependencies with sources, versions/commits, licenses and attribution requirements. |
| `docs/ARCHITECTURE.md` | Architecture, boundaries, important dependencies, data flow, design decisions and future contracts. |
| `docs/PROJECT_STRUCTURE.md` | This directory/module map. |
| `docs/ROADMAP.md` | Completed, current, planned and blocked work. |
| `docs/TESTING.md` | Test categories, exact commands, browser verification checklist and known gaps. |
| `docs/decisions/` | ADR index and accepted records. |

## Dependency Direction

```text
crates/chess-core (pure Rust; no Leptos, DOM or network)
        ▲
        │ used by
src/ (Leptos components + board + mount)
        ▲
        │ compiled and bundled by
Trunk ──┴──► dist/ (hashed JS/WASM/CSS + copies of assets/)
```

- `caw-and-check` depends on `caw-and-check-core`; the core crate must never
  depend on the UI crate, Leptos or browser APIs.
- CSS and components reference local assets; no source file in `src/` or
  `styles/` may contain an `http://` or `https://` URL (checked by tests).
- Documentation links may use absolute URLs to upstream projects, but the
  running app does not fetch them.

## Planned Structure Changes

No placeholder folders or crates exist for future work. Depending on milestone
approval, later changes are expected to add:

- a rules/history layer (planned to use `shakmaty`) and interactive board state;
- separate engine/bot and coach/dialogue modules or crates;
- lesson content, progression and optional browser-local persistence;
- automated browser verification if it becomes maintainable.

Each addition should update this document and, when significant, add an ADR.
