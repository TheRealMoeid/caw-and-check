# Architecture — foundation milestone

## Scope of this milestone

This repository currently contains the **visual foundation** for Caw & Check:

- a Cargo workspace with a Rust/Leptos/WebAssembly application;
- a static, responsive preview of the play screen;
- the vendored Sahne chess-piece SVGs behind a piece-set asset mapping;
- the provided `Untitled.png` analysis image in the side column beside the board;
- an original SVG crow coach avatar and the shell's visual identity;
- native tests for the asset manifest and vendored files.

It deliberately does **not** contain chess rules, move generation, bot search,
calibration, game history, lesson content, dialogue events, probability models
or persistence. Those are separate milestones.

## Workspace layout

```text
chess_game/
├─ Cargo.toml                 # workspace + caw-and-check application package
├─ index.html                 # Trunk entry document
├─ Trunk.toml                 # build, watch and serve settings
├─ src/
│  ├─ lib.rs                  # library entry; wasm32-only mount()
│  ├─ main.rs                 # browser binary entry point
│  ├─ board.rs                # preview board renderer
│  └─ components/
│     ├─ mod.rs
│     ├─ app.rs               # page composition
│     ├─ top_bar.rs           # brand, nav, preview stats, mobile nav
│     ├─ side_panel.rs        # analysis image + moves placeholder
│     ├─ coach_dock.rs        # coach introduction
│     └─ icons.rs             # small inline UI icons
├─ crates/chess-core/         # pure Rust, no browser dependencies
│  └─ src/
│     ├─ pieces.rs            # Piece, Color, PieceKind, PieceSet, asset paths
│     └─ preview.rs           # static starting-position fixture for the shell
├─ styles/main.css            # design tokens, fonts, layout, responsive rules
├─ assets/
│  ├─ Untitled.png            # supplied side-panel image
│  ├─ pieces/sahne/           # 12 vendored SVGs + LICENSE + README
│  ├─ coach/rook-crow.svg     # original character art
│  ├─ brand/favicon.svg       # original brand mark
│  └─ fonts/                  # self-hosted Fredoka and Nunito + OFL texts
├─ tests/foundation_assets.rs # vendored asset, license and hotlink checks
├─ docs/ARCHITECTURE.md
├─ THIRD_PARTY_NOTICES.md
└─ README.md
```

The root package is both the workspace root and the browser application. That
keeps Trunk's natural entry point at the repository root while allowing pure
logic crates to live under `crates/` and be tested natively. Future engine,
curriculum and coach crates are **not** scaffolded as empty folders; they will
be added when their first real functionality arrives.

## Why these choices

### Leptos CSR + Trunk + WebAssembly

Caw & Check is a client-only application in v1: no backend, accounts or server
calls. Leptos client-side rendering gives a single Rust codebase from UI through
to future chess logic, and Trunk handles `wasm-bindgen`, asset copying and local
serving. Trunk copies `assets/` into `dist/assets/` and hashes the generated
CSS/JS/WASM files on build.

`mount()` is compiled only on `wasm32`. Native builds still compile the library
and binary for tests, but do not attempt to touch a browser DOM.

### Pure core crate separate from UI

`caw-and-check-core` has no Leptos, DOM or WebAssembly-specific dependencies.
It can be tested natively with `cargo test`. The visual shell only needs two
things from it today:

1. piece identity and asset paths;
2. a static starting-position fixture for the preview board.

The fixture in `preview.rs` is explicitly **not** a rules engine. It places 32
pieces in arrays for rendering; it does not generate or validate moves.

### Piece artwork behind a piece-set mapping

Board rendering never writes a filename such as `wk.svg`. It calls:

```rust
piece.asset_path(ACTIVE_PIECE_SET)
```

`Piece` (`color` + `kind`) and `PieceSet` live in `chess-core::pieces`.
`PieceSet::Sahne` maps every coloured piece to
`assets/pieces/sahne/<color><kind>.svg`. Adding another SVG set later means
adding a `PieceSet` variant (or a runtime set identifier) and its asset folder;
`BoardPreview` does not need to change its filename logic.

The twelve Sahne SVGs and their MIT-0 `LICENSE` are vendored locally and copied
into the bundle by Trunk. Nothing is hotlinked. See
[`THIRD_PARTY_NOTICES.md`](../THIRD_PARTY_NOTICES.md).

### History kept out of live game state (next milestone contract)

No game history exists yet. The shell reserves a dedicated Moves panel and a
set of disabled replay controls. When history arrives, its contract is:

- the live game state is the authority for legal moves and results;
- a separate review cursor and snapshot list drive what the board displays;
- browsing snapshots never mutates the live position;
- taking back a move in an active rated game truncates live history and marks
  that game unrated practice;
- post-game review is read-only.

Keeping these as separate structures from the start avoids accidental
"rewinding changes the game" bugs later.

### Bot strength separate from character identity (future contract)

The implemented coach is a single character, **Rook**, shown in the coach dock
for the preview screen. Future milestones will keep two independent concepts:

```text
difficulty tier (100..1500 Elo) ──► BotId / SkillProfile        (chess strength)
roster mapping                  ──► CharacterId / CoachProfile  (voice, art, moods)
coach events + engine facts     ──► dialogue selection          (what is said)
```

The engine will know a tier's search and decision profile, never the bird's
name. The coach will receive typed, already-classified events and facts; it
will never choose a legal move or alter an evaluation. For the initial version
all fifteen tiers map to Rook. A later roster map can associate each tier with
its own character and dialogue dataset without changing engine code.

No 15-character system, dialogue bank or bot profile is implemented in this
milestone.

### Untitled.png without cropping

`assets/Untitled.png` is user-provided, 517 × 609 pixels, and kept unchanged.
The analysis figure uses `width: 100%; height: auto` with no fixed height or
`object-fit: cover`, so the full image is always visible beside the board on
desktop and stacks below the board on narrow screens. A native test checks the
PNG signature and dimensions.

### Fonts, style and accessibility

- Fredoka (display) and Nunito (body) are self-hosted under the SIL Open Font
  License so the browser makes no remote requests.
- Visual tokens (colour, radii, spacing, shadows) are CSS custom properties.
- The shell uses landmark elements, labelled sections, a skip link, visible
  focus rings, semantic disabled states for future navigation, and responsive
  layouts down to 320 px.
- Motion is limited; `prefers-reduced-motion` collapses any transitions.
- The preview board is one labelled image for assistive technology rather than
  64 confusing empty buttons. Interactivity will replace that with an
  accessible grid when legal moves exist.

## Testing in this milestone

- `caw-and-check-core` unit tests cover the 12-piece asset-path mapping,
  local-only paths, display names and the static starting fixture.
- `tests/foundation_assets.rs` checks that all 12 Sahne SVGs exist, keep their
  viewBox, contain no remote references, the MIT-0 license is present, the
  analysis PNG has the expected dimensions, shell assets exist, and runtime
  sources contain no remote URLs.
- `trunk build` verifies the WebAssembly/browser bundle.
- Browser verification is performed against a running `trunk serve` instance
  at desktop and mobile widths.

## Known limitations at the end of this milestone

- Navigation items for Learn and Review and all replay buttons are disabled.
- The board is a static starting position; clicking pieces does nothing.
- The coach quote is static and has no event or dialogue system behind it.
- Stats show zero/unrated placeholders; there is no player profile or storage.
- `shakmaty` is intentionally not yet a dependency; it arrives with the rules
  layer in the next milestone.
