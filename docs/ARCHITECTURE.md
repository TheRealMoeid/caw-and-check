# Architecture

This document describes the architecture that exists **today** at the
foundation milestone and separates it clearly from design contracts for later
milestones. For file-level detail see
[`PROJECT_STRUCTURE.md`](PROJECT_STRUCTURE.md); for major decisions see the
[ADRs](decisions/README.md).

## Scope Today

Caw & Check is a client-only Rust/Leptos/WebAssembly application. The
foundation milestone provides:

- a Cargo workspace with a browser app (`caw-and-check`) and a pure domain
  crate (`caw-and-check-core`);
- a static, responsive preview of the play screen;
- the vendored Sahne chess-piece SVGs behind a piece-set mapping;
- the supplied `Untitled.png` analysis image in the side column;
- an original SVG crow coach (Rook) used as brand and preview artwork;
- native tests for the piece/asset model and vendored files;
- this documentation set.

It deliberately does **not** contain chess rules, legal move generation,
history/replay, bot search or calibration, lesson content, dialogue events,
probability models, persistence or a backend. Those are separate milestones;
see [`ROADMAP.md`](ROADMAP.md).

## Principles

1. **Pure logic stays separate from the browser.** `caw-and-check-core` has no
   Leptos, DOM or WebAssembly dependencies and is tested natively.
2. **Rendering does not own asset identity.** Board code asks for a piece's
   path through `Piece::asset_path` instead of hard-coding filenames.
3. **Everything at runtime is local.** No remote fonts, images, stylesheets or
   API calls are made by the app.
4. **Preview copy is honest.** Unimplemented features are disabled or labelled
   as previews; documentation never presents planned features as available.
5. **Decisions are recorded.** Significant choices live in ADRs and are linked
   from the documentation index.

## Runtime Architecture and Data Flow

```text
Browser
  │  GET /
  ▼
index.html (Trunk entry; hashed CSS/JS/WASM references)
  │
  ├─► main-<hash>.css ──► self-hosted font files under assets/fonts/
  │
  └─► caw-and-check-<hash>.js + caw-and-check-<hash>_bg.wasm
          │
          └─► caw_and_check::mount()
                  │  wasm32 only: leptos::mount::mount_to_body(App)
                  ▼
                App (components/app.rs)
                  ├─► TopBar / MobileNav        (components/top_bar.rs)
                  ├─► BoardPreview              (board.rs)
                  │      │
                  │      └─► Piece::asset_path(ACTIVE_PIECE_SET)
                  │              │  assets/pieces/sahne/<color><kind>.svg
                  │              ▼
                  │           local SVG files copied by Trunk
                  ├─► CoachDock                 (components/coach_dock.rs)
                  │      └─► local assets/coach/rook-crow.svg
                  └─► SidePanel                 (components/side_panel.rs)
                         ├─► local assets/Untitled.png
                         └─► disabled Moves/replay preview controls
```

- `index.html` loads the stylesheet and the Trunk-generated module script; the
  generated JavaScript instantiates the WebAssembly binary and calls `mount()`.
- `src/main.rs` sets `console_error_panic_hook` and calls
  `caw_and_check::mount()`. On non-`wasm32` targets `mount()` is a no-op so
  native tests and tooling can compile the library without a DOM.
- `App` composes presentation components from `src/components/`. There is no
  router, store, client-side state machine or network layer yet.
- `BoardPreview` reads a static `starting_position()` fixture from
  `caw-and-check-core::preview` and renders 64 squares as one labelled image
  region. Each occupied square loads its SVG via
  `Piece::asset_path(ACTIVE_PIECE_SET)`.
- `SidePanel` renders the provided analysis image at its intrinsic aspect ratio
  and placeholder move-history/replay UI.
- Trunk copies `assets/` into `dist/assets/` and hashes generated CSS/JS/WASM
  files. Nothing is fetched from a third-party origin at runtime.

## Crate and Layer Responsibilities

| Unit | Path | Responsibility | Depends on |
| --- | --- | --- | --- |
| `caw-and-check` (workspace root) | `Cargo.toml`, `src/` | Browser binary/library, Leptos views, CSS and asset integration; root of the Cargo workspace and Trunk entry point | `caw-and-check-core`, `leptos`, `console_error_panic_hook` |
| `caw-and-check-core` | `crates/chess-core/` | Pure-Rust piece identity, piece-set/asset-path mapping and static preview fixture; future home for rules-independent domain primitives | No external crates |

There are no empty placeholder crates. Future crates (rules/engine, curriculum,
coach) will be added only when their first real functionality arrives.

## Important Dependencies

| Dependency | Version | Role | License |
| --- | --- | --- | --- |
| [`leptos`](https://github.com/leptos-rs/leptos) | `0.8.23` (`csr` feature) | Reactive UI framework compiled to WebAssembly | MIT |
| [`console_error_panic_hook`](https://github.com/rustwasm/console_error_panic_hook) | `0.1.7` | Routes Rust panics to the browser console | MIT OR Apache-2.0 |
| [`caw-and-check-core`](../crates/chess-core/Cargo.toml) | workspace `0.1.0` | Local pure-Rust domain crate | GPL-3.0-or-later |

Build tooling: Rust 1.100.1 with the `wasm32-unknown-unknown` target and Trunk
0.22.3. Trunk runs `cargo build --target wasm32-unknown-unknown`, invokes
`wasm-bindgen` to generate JavaScript glue and the optimized WebAssembly binary,
processes `index.html` and copies assets. Transitive crates are locked in
`Cargo.lock`; full third-party notices are in
[`../THIRD_PARTY_NOTICES.md`](../THIRD_PARTY_NOTICES.md).

`shakmaty` is **not** a dependency yet. It is planned for the rules/history
milestone. No chess engine, probability model or persistence library is present.

## Build and Asset Pipeline

1. `index.html` declares the Trunk CSS link (`styles/main.css`) and a
   `copy-dir` for `assets/`.
2. `Trunk.toml` sets `target = "index.html"`, `dist = "dist"`, watches `src`,
   `crates/chess-core/src`, `styles`, `assets` and `index.html`, and serves on
   `127.0.0.1:8080`.
3. `trunk build` produces a debug Wasm bundle in `dist/`; `trunk build --release`
   produces the optimized release bundle. Both are generated artifacts and are
   ignored by Git.
4. Assets are referenced by browser-relative paths such as
   `assets/pieces/sahne/wk.svg`; CSS fonts use root-relative
   `/assets/fonts/...`. Deploy `dist/` at the site root.

## Design Decisions

Detailed reasoning is recorded in the ADRs:

- [ADR-0001](decisions/0001-rust-leptos-wasm-trunk.md): Rust, Leptos CSR,
  WebAssembly and Trunk for a client-only browser game.
- [ADR-0002](decisions/0002-workspace-root-app-pure-core.md): root app package
  plus pure `caw-and-check-core` workspace member.
- [ADR-0003](decisions/0003-vendored-assets-and-piece-set-mapping.md): vendored
  pieces/fonts, no runtime hotlinking and a piece-set mapping.
- [ADR-0004](decisions/0004-licensing.md): GPL-3.0-or-later for original work,
  third-party exceptions and the excluded user-provided image.
- [ADR-0005](decisions/0005-live-state-and-coach-decoupling.md): separate live
  state from history and bot strength from coach identity (design contract; not
  implemented).

### Asset identity and piece sets

`Piece` (`color` + `kind`), `PieceKind`, `Color`, `PieceSet` and
`Piece::asset_path` live in `crates/chess-core/src/pieces.rs`. `PieceSet::Sahne`
maps every coloured piece to `assets/pieces/sahne/<color><kind>.svg`. Adding
another SVG set later means adding a `PieceSet` variant (or runtime set
identifier) and its folder; `BoardPreview` does not know individual filenames.

All twelve Sahne SVGs and their MIT-0 `LICENSE` are vendored unmodified in
`assets/pieces/sahne/`; provenance is recorded in
`assets/pieces/sahne/README.md` and `THIRD_PARTY_NOTICES.md`. Fredoka and Nunito
are self-hosted with their OFL texts so the page makes no third-party requests.
The supplied `Untitled.png` is copied unchanged (517 × 609) and displayed with
`width: 100%; height: auto` inside the analysis panel, with no crop or fixed
aspect container. A native test checks its PNG signature and dimensions.

### Styling and accessibility

- `styles/main.css` defines design tokens (colour, radii, spacing, shadows) as
  CSS custom properties and includes responsive rules down to 320 px.
- The layout switches from board + side column on desktop to a single column
  on narrower screens; the side column shows the analysis image and moves
  placeholder. A fixed mobile bottom navigation appears at ≤960 px.
- Landmarks, labelled sections, a skip link, visible `:focus-visible` rings,
  disabled states for future controls and `prefers-reduced-motion` handling are
  present.
- The preview board is exposed as a single labelled image rather than 64
  non-interactive buttons. When legal moves exist, this will be replaced with
  an accessible interactive grid.

## Contracts for Future Milestones (Not Implemented)

These are design agreements that guide upcoming work. No corresponding code
exists yet.

### Live game state and history/review

The shell reserves a Moves panel and disabled replay controls, but no game
history exists. When history arrives:

- the live game state is the authority for legal moves and results;
- a separate review cursor and snapshot list drive what the board displays;
- browsing snapshots never mutates the live position;
- taking back a move in an active rated game truncates live history and marks
  that game unrated practice;
- post-game review is read-only.

Keeping display/review snapshots separate from live state avoids "rewinding
changes the game" bugs.

### Bot strength and coach identity

Only one coach, Rook, is represented today — as static SVG artwork and copy.
Future milestones will keep independent concepts:

```text
difficulty tier (100..1500 Elo) ──► BotId / SkillProfile        (chess strength)
roster mapping                  ──► CharacterId / CoachProfile  (voice, art, moods)
coach events + engine facts     ──► dialogue selection          (what is said)
```

The engine will know a tier's search and decision profile, never the bird's
name. The coach will receive typed, already-classified events and facts; it
will never choose a legal move or alter an evaluation. For v1 all fifteen tiers
are intended to map to Rook; a later roster map can associate tiers with other
characters without changing engine code. No 15-character system, dialogue bank
or bot profile is implemented yet.

## Testing and Verification

- `cargo test --workspace` runs unit tests in `caw-and-check-core` and
  integration tests in `tests/foundation_assets.rs`.
- `cargo fmt`, `cargo clippy` and `cargo doc --workspace --no-deps` cover style,
  lints and public API documentation.
- `trunk build` and `trunk build --release` verify the browser bundle.
- Manual browser verification against `trunk serve` checks layout, asset
  loading, fonts, offlining and accessibility states. See
  [`TESTING.md`](TESTING.md) for the procedure and current results.

## Known Limitations

- Learn, Review and replay controls are disabled; the Moves panel is empty.
- The board renders a static starting position; there is no interaction,
  legality checking, clocks or result handling.
- The coach introduction is static copy; there is no event or dialogue system.
- Stats show zero/Unrated placeholders; there is no profile, persistence or
  rating logic.
- No backend, accounts, online play or telemetry.
- There is no committed automated browser test harness; browser verification is
  currently a documented manual checklist.
