# Project Structure

This document maps the repository's directories and modules as they exist at
the Engine Core milestone. For architectural reasoning and data flow see
[`ARCHITECTURE.md`](ARCHITECTURE.md).

## Repository Tree

```text
caw-and-check/                     # repository root (also the Cargo package root)
├─ .gitignore                      # ignores target/, dist/, .trunk/ and local tool files
├─ Cargo.toml                      # workspace + caw-and-check application package
├─ Cargo.lock                      # pinned dependency graph (committed)
├─ Trunk.toml                      # Trunk build/watch/serve configuration
├─ index.html                      # Trunk entry document; links CSS and copies assets/licenses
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
│  ├─ chess-core/                  # pure-Rust domain crate (no browser dependencies)
│  │  ├─ Cargo.toml                # depends on shakmaty 0.31.0 and arrayvec 0.7.9
│  │  ├─ src/
│  │  │  ├─ lib.rs                 # crate docs and module declarations
│  │  │  ├─ pieces.rs              # Piece, Color, PieceKind, PieceSet, asset paths
│  │  │  ├─ position.rs            # Square, Move, MoveList, Position, FEN/SAN, legal moves/status, key/pieces
│  │  │  ├─ game.rs                # Game, MoveRecord, draws, takeback, repetition, positions()
│  │  │  └─ review.rs              # ReviewCursor over game snapshots (read-only)
│  │  └─ tests/
│  │     ├─ rules.rs               # perft, castling, en passant, promotion, status, SAN/FEN
│  │     └─ history.rs             # snapshots, review, takeback, repetition and draw rules
│  ├─ engine-protocol/             # pure serializable engine contract (no rules or browser APIs)
│  │  ├─ Cargo.toml                # depends on serde; serde_json in tests
│  │  └─ src/lib.rs                # v1 request/response/limits/score/error types, LevelId, ProfileId
│  └─ engine/                      # pure-Rust baseline engine (no Leptos/DOM)
│     ├─ Cargo.toml                # depends on core + engine-protocol; serde_json in tests
│     ├─ src/
│     │  ├─ lib.rs                 # crate docs and exports
│     │  ├─ clock.rs               # Clock, CancellationToken, CancelFlag, native-only SystemClock
│     │  ├─ profile.rs             # preview-baseline profile, registry and limit resolution
│     │  ├─ eval.rs                # classical tapered evaluation
│     │  ├─ tt.rs                  # fixed-size generation/full-key transposition table
│     │  ├─ search.rs              # iterative-deepening PVS, quiescence, limits, draws, PV
│     │  ├─ engine.rs              # request validation and engine facade
│     │  └─ bin/engine-bench.rs    # native development benchmark runner
│     └─ tests/
│        └─ engine.rs              # end-to-end request/search/limit/draw/error tests
├─ src/                            # caw-and-check Leptos application crate
│  ├─ main.rs                      # binary entry: panic hook + mount()
│  ├─ lib.rs                       # library entry, wasm32-only mount(), module exports
│  ├─ board.rs                     # ChessBoard roving-tabindex grid + promotion <dialog> + unit tests
│  ├─ play.rs                      # PlayState controller, move-list/status helpers, unit tests
│  └─ components/
│     ├─ mod.rs                    # component module declarations
│     ├─ app.rs                    # App: provides PlayState and composes the screen
│     ├─ top_bar.rs                # TopBar (local actions) and MobileNav
│     ├─ player_strip.rs           # PlayerStrip: local roles, turn state, piece avatars
│     ├─ game_controls.rs          # status banner, draw claims, review banner, actions
│     ├─ dialogs.rs                # AboutDialog and ConfirmDialog native dialogs
│     ├─ side_panel.rs             # analysis image, move list/review nav, read-only FEN
│     ├─ coach_dock.rs             # CoachDock: static Rook introduction
│     └─ icons.rs                  # inline UI icon set used by components
├─ styles/
│  └─ main.css                     # tokens, font faces, layout, interactive/responsive rules
├─ tests/
│  └─ foundation_assets.rs         # integration checks on assets, licenses and sources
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
      ├─ 0005-live-state-and-coach-decoupling.md
      ├─ 0006-shakmaty-rules-and-draws.md
      ├─ 0007-history-review-takeback.md
      └─ 0008-engine-core-protocol-and-profile-boundaries.md
```

Generated and local-only paths (ignored by Git):

| Path | Produced by | Notes |
| --- | --- | --- |
| `target/` | Cargo | Native and Wasm build artifacts |
| `dist/` | `trunk build` / `trunk build --release` | Deployable static site, including copied `assets/`, `LICENSE` and `THIRD_PARTY_NOTICES.md` |
| `.trunk/` | Trunk | Optional local Trunk cache/metadata |
| `.idea/`, `.vscode/`, `*.swp`, OS files | Local tools | Editor/OS artifacts |

## Module Responsibilities

### Workspace root — `caw-and-check`

The root `Cargo.toml` is both the Cargo workspace definition and the browser
application package. This keeps Trunk's default entry point (`index.html`) and
`cargo build --target wasm32-unknown-unknown` at the repository root. The root
package does not depend on `shakmaty`.

| File | Responsibility |
| --- | --- |
| `src/main.rs` | Installs `console_error_panic_hook` and calls `caw_and_check::mount()`. Compiled as the `caw-and-check` binary. |
| `src/lib.rs` | Exposes `board`, `components`, `play`, `App` and `mount()`. `mount()` calls `leptos::mount::mount_to_body(App)` only on `wasm32`; native builds get a no-op so tests compile. |
| `src/play.rs` | `PlayState`: separate signals for the live `Game`, `ReviewCursor`, selection, active board square, promotion prompt, pending confirmation and About dialog; handles clicks, promotions, review navigation, draw claims, takeback/new-game confirmations and display helpers (including check/checkmate king square) plus native unit tests. |
| `src/board.rs` | `ChessBoard`: accessible grid of 64 square buttons with single-Tab-stop roving `tabindex`, arrow-key focus/active-square movement, Enter/Space activation, ARIA labels/states and legal-target/capture/check/last-move styling; `PromotionPicker` is a native focus-managed `<dialog>` with labelled Q/R/B/N choices, Cancel and destination focus restoration. Piece images come from `Piece::asset_path`; includes arrow-neighbor and roving-tabindex unit tests. |
| `src/components/mod.rs` | Declares the component submodules. |
| `src/components/app.rs` | `App`: provides `PlayState` context and composes skip link, top bar, stage header, player strips, board, game controls, coach dock, side panel, footer, mobile navigation and dialogs. |
| `src/components/top_bar.rs` | `TopBar` (brand, desktop nav, local new-game and About & licenses actions) and `MobileNav` (fixed bottom nav for ≤960 px). Learn/Review remain disabled; Play is current. |
| `src/components/player_strip.rs` | `PlayerStrip`: one local side's name, role, turn/final badge and Sahne knight avatar. |
| `src/components/game_controls.rs` | `GameControls`: review banner, status banner, unrated-practice badge, claimable-draw buttons, Take back move and New local game actions with explanatory notes. |
| `src/components/dialogs.rs` | `AboutDialog` (embedded canonical `LICENSE` and `THIRD_PARTY_NOTICES.md`, local file links) and `ConfirmDialog` (takeback/new game), both native `<dialog>` elements; the promotion `<dialog>` lives in `board.rs`. |
| `src/components/side_panel.rs` | `SidePanel`: provided `Untitled.png`, real move list grouped in rows, first/previous/next/latest review navigation and read-only FEN `<textarea>`. |
| `src/components/coach_dock.rs` | `CoachDock`: static Rook portrait, name, role, quote and scope note; no dialogue engine. |
| `src/components/icons.rs` | `Icon`: inline decorative SVG glyphs for navigation and controls (including first/previous/next/last). |
| `styles/main.css` | `@font-face` declarations, CSS custom properties, layout, interactive board/promotion-dialog/move-list/dialog states, responsive rules and reduced-motion handling. |
| `index.html` | Trunk entry document: metadata, favicon, CSS link, asset `copy-dir`, `copy-file` directives for `LICENSE` and `THIRD_PARTY_NOTICES.md`, and `<noscript>` fallback. |

### Pure domain crate — `caw-and-check-core`

`crates/chess-core` depends on `shakmaty 0.31.0` and `arrayvec 0.7.9` and has no
Leptos, DOM or browser dependencies. It can be compiled and tested with
`cargo test -p caw-and-check-core`.

| File | Responsibility |
| --- | --- |
| `src/lib.rs` | Crate documentation and module declarations (`pieces`, `position`, `game`, `review`). |
| `src/pieces.rs` | `Color`, `PieceKind`, `Piece`, `PieceSet`, `ACTIVE_PIECE_SET`, `PROMOTION_CHOICES`, `all_pieces()`. `Piece::asset_path` turns piece identity plus a set into a local asset path. Includes unit tests for path mapping and display names. |
| `src/position.rs` | `Square`, `Move`, `MoveList` (fixed capacity 271; overflow panics loudly instead of truncating), `Position`, `PositionStatus`, `PositionError`, `MoveError`. Wraps Shakmaty for legal moves, captures/castling/en passant/promotion, FEN/SAN, check/checkmate/stalemate/insufficient material, and exposes FIDE-aware `Eq`/`Hash` for repetition. Engine-support APIs: `legal_moves_list()`, `pieces()`, `position_key()` (Zobrist64 with legal en passant), `is_insufficient_material()`, `play_generated()` and `Square::index()`. Unit tests cover square parsing, position equality, key parity, pieces and generated-move play. |
| `src/game.rs` | `Game`, `GameStatus`, `MoveRecord`, `GameError`, `DrawReason`, `DrawClaim`, `DrawClaimError`. Owns the live position, immutable snapshots, repetition counts, automatic/claimable draws, takeback and the unrated-practice flag. `positions()` exposes chronological snapshots for engine repetition seeds. |
| `src/review.rs` | `ReviewCursor`: a clamped read-only ply selector that reads game snapshots and status without mutating live state. |
| `tests/rules.rs` | Integration tests: standard perft counts, castling legality/rights, en passant legality/expiry, promotion choices and capture notation, check/checkmate/stalemate, insufficient material, SAN disambiguation and FEN round-tripping. |
| `tests/history.rs` | Integration tests: FIDE repetition equality/hashing, SAN/snapshot records, review cursor clamping/isolation, takeback from ongoing/checkmate/draw positions, stale move rejection, threefold/fivefold and 50/75-move rules, checkmate precedence over 75-move draw, insufficient-material FEN start and promotion history. |

### Protocol crate — `caw-and-check-engine-protocol`

`crates/engine-protocol` depends only on `serde` (and `serde_json` in tests).
It has no rules, search, browser or character code and can be tested with
`cargo test -p caw-and-check-engine-protocol`.

| File | Responsibility |
| --- | --- |
| `src/lib.rs` | `PROTOCOL_VERSION`, `MIN_LEVEL`/`MAX_LEVEL` (1–30), `MAX_SEARCH_DEPTH`, validated `LevelId` and `ProfileId`, `PromotionPiece`, `MoveChoice`, `SearchLimits`, `SearchRequest` (including the `history_keys` length `ply + 1`, final-key and terminal-draw contracts), `SearchResponse`, `SearchOutcome`, `SearchResult`, `SearchDiagnostics`, `SearchStopReason`, `Score`, `EngineError`/`EngineErrorCode`, plus JSON round-trip tests. |

### Engine crate — `caw-and-check-engine`

`crates/engine` depends only on `caw-and-check-core` and
`caw-and-check-engine-protocol` (and `serde_json` in tests). It compiles
natively and for `wasm32-unknown-unknown` (Wasm build omits native
`SystemClock`). It can be tested with `cargo test -p caw-and-check-engine`.

| File | Responsibility |
| --- | --- |
| `src/lib.rs` | Crate docs, module declarations and public exports. |
| `src/clock.rs` | `Clock`/`CancellationToken` traits, `NeverCancel`, `CancelFlag` and native-only `SystemClock`. |
| `src/profile.rs` | `BASELINE_PROFILE_ID` (`preview-baseline`), `BASELINE_DEFAULT_LIMITS`, `Profile`, `ProfileRegistry` (only implemented profiles; only the unnumbered baseline built in), `ResolvedLimits` and `resolve_limits` with validation. |
| `src/eval.rs` | Classical tapered evaluation (material, mirrored PSTs, bishop pair, doubled/isolated pawns, tempo) with symmetry and material tests. |
| `src/tt.rs` | Fixed-size power-of-two transposition table with generation tags, full-key verification, depth replacement, halfmove-clock and repetition-context fingerprint storage; zero bytes disables it. |
| `src/search.rs` | Validated search engine core: iterative-deepening PVS, quiescence with check evasions, context-guarded TT score cutoffs with cross-context move-ordering probes, MVV-LVA/killer/history ordering, optional claimable threefold/50-move actions, automatic fivefold/75-move/insufficient-material draws with checkmate precedence, non-claiming root search, limits, cancellation, legal fallback, context-matched PV extraction and score conversion. |
| `src/engine.rs` | `Engine` facade, default 4 MiB table budget, request validation (protocol version, FEN, history key length/last key, profile, limits) and structured error responses. |
| `src/bin/engine-bench.rs` | Native development/calibration benchmark binary over six fixed positions; not bundled in the app. |
| `tests/engine.rs` | End-to-end tests: mate-in-one, quiet-move checkmate precedence over move-count draws, KQK forced mate, free capture, promotion, opening legality, zero budgets, cancellation, hard/soft fake-clock deadlines, node ceiling, determinism/TT on-off, terminal and claimable-draw positions, same-FEN different-history repetition fixtures, repetition TT-on/off agreement, invalid history lengths, 50-move avoidance and structured errors. |

### Assets, styles and tests

| Path | Responsibility |
| --- | --- |
| `assets/pieces/sahne/` | 12 vendored Sahne SVGs + upstream `LICENSE` (MIT-0) + `README.md` provenance notes. Referenced through `Piece::asset_path` for board, promotion dialog and player avatars. |
| `assets/fonts/` | Self-hosted Fredoka and Nunito variable fonts with their `OFL.txt` license texts; loaded by `@font-face` in `styles/main.css`. |
| `assets/coach/rook-crow.svg` | Original Rook character illustration used in the brand mark and coach dock. |
| `assets/brand/favicon.svg` | Original brand favicon referenced by `index.html`. |
| `assets/Untitled.png` | User-supplied analysis-panel image, copied unchanged. |
| `tests/foundation_assets.rs` | Integration tests: all 12 Sahne SVGs exist with original viewBox and no remote references; MIT-0 license retained; `Untitled.png` signature and 517 × 609 dimensions; shell/license assets exist; `LICENSE` and `THIRD_PARTY_NOTICES.md` are copied by Trunk and embedded in the About dialog; runtime sources contain no remote URLs. |

### Documentation

| Path | Responsibility |
| --- | --- |
| `README.md` | Entry point: goals, current status, stack, prerequisites, installation, local run, tests, production build, docs index, licensing. |
| `CHANGELOG.md` | Implemented changes by milestone/version. |
| `CONTRIBUTING.md` | Setup, conventions, testing and documentation requirements, PR workflow and contribution licensing. |
| `THIRD_PARTY_NOTICES.md` | Third-party assets and dependencies with sources, versions/commits, licenses and attribution requirements; Rust inventory generated from `cargo metadata`. |
| `docs/ARCHITECTURE.md` | Architecture, boundaries, important dependencies, data flow, rules/history semantics, design decisions and future contracts. |
| `docs/PROJECT_STRUCTURE.md` | This directory/module map. |
| `docs/ROADMAP.md` | Completed, current, planned and blocked work. |
| `docs/TESTING.md` | Test categories, exact commands, browser verification checklist and known gaps. |
| `docs/decisions/` | ADR index and accepted records (0001–0008). |

## Dependency Direction

```text
crates/chess-core (pure Rust; depends on shakmaty + arrayvec)
        ▲
        ├───────────────────────────────┐
        │ rules/types only              │ rules/types only
crates/engine-protocol             crates/engine (search/eval/TT/profiles)
(plain serde data)  ◄──────────────┘ depends on protocol
        ▲
        │ future app/worker uses protocol only (not connected yet)
src/ (Leptos components + PlayState + board + mount)
        ▲
        │ compiled and bundled by
Trunk ──┴──► dist/ (hashed JS/WASM/CSS + copies of assets/, LICENSE, THIRD_PARTY_NOTICES.md)
```

- `caw-and-check` depends on `caw-and-check-core`; the core crate must never
  depend on the UI crate, Leptos, browser APIs, the engine or the protocol.
- `caw-and-check-engine` depends on core (for rules/positions) and
  `caw-and-check-engine-protocol` (for request/result data). It must never
  depend on Leptos, browser APIs, the app or character data.
- `caw-and-check-engine-protocol` contains plain serializable data only; it
  must not depend on rules, search, browser APIs or character data.
- The app does not yet depend on the engine or protocol; that connection is
  planned for the separate browser-worker milestone.
- `shakmaty` is declared only by `caw-and-check-core`; UI and engine code use
  core types. `arrayvec` is declared only by core; `serde_json` is a dev-only
  test dependency of the protocol/engine crates.
- CSS and components reference local assets; no source file in `src/` or
  `styles/` may contain an `http://` or `https://` URL (checked by tests).
- Documentation links may use absolute URLs to upstream projects, but the
  running app does not fetch them.

## Planned Structure Changes

No placeholder folders or crates exist for future work. Depending on milestone
approval, later changes are expected to add:

- a lazy Wasm worker/bridge and preview computer-mode UI using the protocol;
- coach/dialogue modules or crates and the future 30-level profile ladder;
- lesson content, progression and optional browser-local persistence;
- clocks/rated play and possibly fuller dead-position/claim handling;
- dev-only browser test harness if it can be maintained cleanly.

Each addition should update this document and, when significant, add an ADR.
