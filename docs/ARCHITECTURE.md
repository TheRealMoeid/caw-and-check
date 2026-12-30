# Architecture

This document describes the architecture that exists **today** at the Rules &
History milestone and separates it clearly from design contracts for later
milestones. For file-level detail see [`PROJECT_STRUCTURE.md`](PROJECT_STRUCTURE.md);
for major decisions see the [ADRs](decisions/README.md).

## Scope Today

Caw & Check is a client-only Rust/Leptos/WebAssembly application. The Rules &
History milestone provides:

- a Cargo workspace with a browser app (`caw-and-check`) and a pure domain
  crate (`caw-and-check-core`);
- a responsive play screen with interactive legal chess for two local players;
- legal-move highlighting, captures, castling, en passant and a focus-managed
  Q/R/B/N promotion dialog using native `<dialog>`;
- check, checkmate, stalemate and draw handling (insufficient material,
  threefold and fivefold repetition, 50-move and 75-move rules);
- real move history with SAN, a read-only FEN panel, first/previous/next/latest
  review navigation and clickable move rows;
- a read-only review cursor separate from the authoritative live game;
- explicit takeback and new-game confirmations; takeback truncates live history
  and marks the game as unrated practice;
- native `<dialog>` overlays for About & licenses, destructive confirmations and
  pawn promotion, with canonical license files embedded and copied into
  `dist/`;
- the vendored Sahne chess-piece SVGs behind a piece-set mapping, the supplied
  `Untitled.png` analysis reference image and the original Rook crow artwork;
- native tests for rules, history, draws, review, the UI play controller and
  vendored assets/licensing files;
- this documentation set.

It deliberately does **not** contain a bot or engine search, calibration, lesson
content, coach dialogue, clocks, XP/streak/rating progression, persistence or a
backend. Those are separate milestones; see [`ROADMAP.md`](ROADMAP.md).

## Principles

1. **Pure logic stays separate from the browser.** `caw-and-check-core` has no
   Leptos, DOM or WebAssembly dependencies and is tested natively. `shakmaty`
   is used only inside that crate.
2. **Rendering does not own asset identity.** Board code asks for a piece's
   path through `Piece::asset_path` instead of hard-coding filenames.
3. **Everything at runtime is local.** No remote fonts, images, stylesheets or
   API calls are made by the app. Legal links in the About dialog point to
   copied local files.
4. **Copy is honest.** Unimplemented features are disabled or labelled as later
   milestones; limitations such as intended-move draw claims are stated where
   rules are described.
5. **Live play and review are separate.** The live game is the single authority
   for moves and results; the review cursor only reads snapshots.
6. **Decisions are recorded.** Significant choices live in ADRs and are linked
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
                App (components/app.rs) — provides PlayState context
                  ├─► TopBar / MobileNav        (components/top_bar.rs)
                  ├─► PlayerStrip (Black/White) (components/player_strip.rs)
                  ├─► ChessBoard + PromotionPicker (board.rs)
                  │      │  reads/writes via PlayState
                  │      └─► Piece::asset_path(ACTIVE_PIECE_SET)
                  │              │  assets/pieces/sahne/<color><kind>.svg
                  │              ▼
                  │           local SVG files copied by Trunk
                  ├─► GameControls              (components/game_controls.rs)
                  ├─► CoachDock                 (components/coach_dock.rs)
                  │      └─► local assets/coach/rook-crow.svg
                  ├─► SidePanel                 (components/side_panel.rs)
                  │      ├─► local assets/Untitled.png
                  │      └─► move list, review navigation, read-only FEN
                  ├─► AboutDialog               (components/dialogs.rs)
                  │      ├─► embedded LICENSE + THIRD_PARTY_NOTICES.md
                  │      └─► local license links copied by Trunk
                  └─► ConfirmDialog             (components/dialogs.rs)

PlayState (src/play.rs)
  ├─► Game (core) ──► Position / Move / Square ──► shakmaty::Chess
  ├─► ReviewCursor (core) — read-only ply selection
  └─► selected / active square / promotion / confirm / about signals
```

- `index.html` loads the stylesheet and the Trunk-generated module script; the
  generated JavaScript instantiates the WebAssembly binary and calls `mount()`.
- `src/main.rs` sets `console_error_panic_hook` and calls
  `caw_and_check::mount()`. On non-`wasm32` targets `mount()` is a no-op so
  native tests and tooling compile the library without a DOM.
- `App` creates `PlayState::new()`, provides it as context and composes the
  presentation components. There is no router, store, network layer or
  persistence yet.
- `ChessBoard` renders 64 `role="gridcell"` buttons inside `role="row"`
  containers in a labelled `role="grid"`. It uses a roving `tabindex`: only
  `PlayState`'s active square has `tabindex="0"` and the other 63 squares have
  `tabindex="-1"`, so the board is one page Tab stop. Arrow keys move DOM focus
  and update the active square (clamped at board edges); focus events and
  clicks also update it, and native Enter/Space button activation selects
  squares or plays moves. Tab exits the board normally and Shift+Tab returns to
  the active square. The active square starts/resets at `a8` (the first square
  in DOM/reading order), follows successful move destinations, survives review
  navigation/takebacks, and returns to the destination square after promotion
  cancellation. Square buttons request piece SVGs via
  `Piece::asset_path(ACTIVE_PIECE_SET)`, expose selected/legal/capture/check/
  read-only states in ARIA labels and classes, and highlight the checked king
  for both ongoing check and checkmate. In historical review or after game end
  they stay focusable for reading but ignore activation.
- `PromotionPicker` (in `board.rs`) is a native `<dialog>` opened with
  `show_modal()`, labelled by its heading and described by its pawn/reaches
  text. Queen is focused on open; Tab/Shift+Tab cycle within the Q/R/B/N and
  Cancel buttons. Escape or Cancel clears the pending promotion and selection
  without playing the move and restores focus to the destination board square;
  choosing a promotion plays the move and returns focus to the destination.
  Piece images continue to come from `Piece::asset_path`.
- `PlayState` handles square clicks, active-square tracking, promotion choice,
  review navigation, draw claims, confirmations and dialog state. It calls into
  `Game` for live mutations and updates `ReviewCursor` separately for
  navigation.
- `SidePanel` renders the supplied analysis image at its intrinsic aspect
  ratio, the real move list, navigation controls and a read-only FEN
  `<textarea>`.
- `AboutDialog`, `ConfirmDialog` and the promotion dialog all use native
  `<dialog>` elements opened with `show_modal()` and closed with
  `close()`/Escape, which keeps focus inside the modal while open. The About
  dialog embeds `LICENSE` and `THIRD_PARTY_NOTICES.md` via `include_str!`, and
  `index.html` copies both files into `dist/` for the local links.
- Trunk copies `assets/` into `dist/assets/` and hashes generated CSS/JS/WASM
  files. Nothing is fetched from a third-party origin at runtime.

## Crate and Layer Responsibilities

| Unit | Path | Responsibility | Depends on |
| --- | --- | --- | --- |
| `caw-and-check` (workspace root) | `Cargo.toml`, `src/` | Browser binary/library, Leptos views, `PlayState`, CSS and asset integration; root of the Cargo workspace and Trunk entry point | `caw-and-check-core`, `leptos`, `console_error_panic_hook` |
| `caw-and-check-core` | `crates/chess-core/` | Pure-Rust piece identity and asset mapping, standard chess positions/moves/SAN/FEN, live games/history/draws, and review cursor | `shakmaty` |

There are no empty placeholder crates. Future crates (engine, curriculum,
coach) will be added only when their first real functionality arrives.

## Important Dependencies

| Dependency | Version | Role | License |
| --- | --- | --- | --- |
| [`leptos`](https://github.com/leptos-rs/leptos) | `0.8.23` (`csr` feature) | Reactive UI framework compiled to WebAssembly | MIT |
| [`console_error_panic_hook`](https://github.com/rustwasm/console_error_panic_hook) | `0.1.7` | Routes Rust panics to the browser console | MIT OR Apache-2.0 |
| [`shakmaty`](https://github.com/niklasf/shakmaty) | `0.31.0` | Standard chess rules, legal moves, SAN/FEN, FIDE-aware position equality and draw primitives; declared only by `caw-and-check-core` | GPL-3.0-or-later |
| [`caw-and-check-core`](../crates/chess-core/Cargo.toml) | workspace `0.1.0` | Local pure-Rust domain crate | GPL-3.0-or-later |

Build tooling: Rust 1.100.1 with the `wasm32-unknown-unknown` target and Trunk
0.22.3. Trunk runs `cargo build --target wasm32-unknown-unknown`, invokes
`wasm-bindgen` to generate JavaScript glue and the WebAssembly binary, processes
`index.html` and copies assets. Transitive crates are locked in `Cargo.lock`;
full third-party notices are in
[`../THIRD_PARTY_NOTICES.md`](../THIRD_PARTY_NOTICES.md).

No chess engine, probability model, persistence library or router is present.
The app crate has no direct `shakmaty` dependency.

## Rules, History and Draw Semantics

These behaviors live in `crates/chess-core` and are surfaced through
`PlayState`:

- **Rules source:** `Position` wraps `shakmaty::Chess` and converts legal moves
  into core `Move` values. For castling, `Move::to()` is the king's destination
  (`g1`/`c1`/`g8`/`c8`); for en passant it is the capturing pawn's destination.
  `Move` values can only be produced by legal-move generation, and `Game::play`
  re-validates legality before recording.
- **FEN display vs repetition:** `Position::fen()` formats with
  `EnPassantMode::Always` so the FEN panel shows an en passant target after any
  double pawn push. Repetition uses `Position`'s `Eq`/`Hash`, which forward to
  Shakmaty's FIDE-aware comparison: piece placement, side to move, castling
  rights and legally available en passant captures matter; halfmove/fullmove
  counters do not.
- **Live history:** `Game` stores one `MoveRecord` per played move, including
  the move, SAN, side, an owned immutable `Position` snapshot and the status
  immediately after the move. `position_at(ply)`, `record_at(ply)` and
  `status_at(ply)` read snapshots; the live ply is the current `ply_count()`.
- **Automatic draws:** after each move, status is evaluated in this order:
  checkmate, stalemate, Shakmaty insufficient material, fivefold repetition,
  then the 75-move rule (`halfmove_clock >= 150`). Because checkmate is checked
  first, a mating move that also reaches the 75-move threshold is a win, not a
  draw.
- **Claimable draws:** while the live game is ongoing, `claimable_draws()`
  reports threefold repetition (position occurred at least three times) and the
  50-move rule (`halfmove_clock >= 100`) for the current position. The UI shows
  explicit claim buttons only at the live cursor; claiming sets the live status
  to the matching `DrawReason`.
- **Insufficient material vs dead positions:** insufficient material is
  Shakmaty's standard material test, not a complete dead-position detector for
  every position where checkmate is impossible. The code and docs do not claim
  otherwise.
- **Intended-move draw claims are out of scope:** claiming a draw by declaring
  an intended move in advance (which would create a threefold repetition, reach
  50 moves, or complete 75 moves) is not implemented. Likewise there is no
  clock/timeout draw, draw offer or resignation control in this milestone.
- **Takeback and unrated practice:** `Game::take_back()` removes the most
  recent live record, decrements its repetition count, restores the previous
  position and status (including from checkmate or a claimed draw), clears any
  claimed draw and sets `unrated_practice = true`. It is the only history
  truncation path.
- **Review isolation:** `ReviewCursor` stores a ply, clamps when read and only
  reads `Game`. `PlayState` manipulates the cursor only on navigation and clears
  selection/promotion; board activation is ignored unless the cursor is at the
  live ply. History browsing never changes the live game or its repetition
  counts.

Detailed reasoning is in
[ADR-0006](decisions/0006-shakmaty-rules-and-draws.md) and
[ADR-0007](decisions/0007-history-review-takeback.md).

## Build and Asset Pipeline

1. `index.html` declares the Trunk CSS link (`styles/main.css`), a `copy-dir`
   for `assets/`, and `copy-file` directives for `LICENSE` and
   `THIRD_PARTY_NOTICES.md`.
2. `Trunk.toml` sets `target = "index.html"`, `dist = "dist"`, watches `src`,
   `crates/chess-core/src`, `styles`, `assets`, `index.html`, `LICENSE` and
   `THIRD_PARTY_NOTICES.md`, and serves on `127.0.0.1:8080`.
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
  state from history and bot strength from coach identity. The live/review
  separation is implemented; the bot/coach separation remains a design
  contract.
- [ADR-0006](decisions/0006-shakmaty-rules-and-draws.md): Shakmaty in the core
  crate for rules, FIDE-aware position equality and draws, with documented
  claim limitations.
- [ADR-0007](decisions/0007-history-review-takeback.md): authoritative live
  `Game`, read-only `ReviewCursor`, explicit takeback/new-game confirmation and
  local-only history UI.

### Asset identity and piece sets

`Piece` (`color` + `kind`), `PieceKind`, `Color`, `PieceSet` and
`Piece::asset_path` live in `crates/chess-core/src/pieces.rs`. `PieceSet::Sahne`
maps every coloured piece to `assets/pieces/sahne/<color><kind>.svg`. Adding
another SVG set later means adding a `PieceSet` variant (or runtime set
identifier) and its folder; board and promotion-dialog code do not know
individual filenames.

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
  on narrower screens; the side column contains the analysis image, move list,
  review navigation and FEN panel. A fixed mobile bottom navigation appears at
  ≤960 px.
- The board is an interactive accessible grid with `role="grid"`, rows and
  gridcell buttons. It uses a single-Tab-stop roving `tabindex` (one active
  square at `0`, all others at `-1`) with arrow-key focus movement and native
  Enter/Space activation. Each square has a descriptive `aria-label` (piece,
  selected state, legal move/capture, check, read-only review), plus
  `aria-selected`, `aria-disabled`, visible `:focus-visible` styling and empty
  alt text on piece images because the square button carries the label. The
  checked king is highlighted and announced for both check and checkmate.
- Historical review is read-only: cells remain focusable for inspection but
  clicks/activation are ignored and a status banner explains how to return to
  live. Review navigation preserves the active board square so returning to the
  board resumes at the same tab stop.
- Native `<dialog>` elements provide modal focus handling, Escape dismissal and
  backdrop styling for About/licenses, confirmations and promotion. The
  promotion dialog has an accessible name/description, starts focus on Queen,
  keeps Tab/Shift+Tab inside its buttons and returns focus to the destination
  square after Escape, Cancel or a completed promotion. Status, review banner
  and claim bar use live regions; the move list and promotion choices use
  labelled groups. A skip link and `prefers-reduced-motion` handling remain
  present.
- Icons are inline SVG glyphs hidden from assistive technology; no new chess
  artwork or fonts were introduced for this milestone. Player strips reuse the
  Sahne knight SVG as an avatar through `Piece::asset_path`.

## Contracts for Future Milestones (Not Implemented)

These are design agreements that guide upcoming work. No corresponding code
exists yet beyond the static coach card and disabled navigation items.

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

### Persistence, clocks and rated play

The current game is in memory only. Clocks, rated status, accounts and
browser-local persistence are not implemented. `unrated_practice` exists so a
future rated mode has an explicit signal from the start; today it only marks a
takeback in local practice and resets on a new game.

## Testing and Verification

- `cargo test --workspace` runs app `PlayState` and board keyboard/roving
  helper unit tests, core unit tests, rules and history integration tests, and
  asset/license integration tests.
- `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and
  strict `cargo doc --workspace --no-deps` (with `RUSTDOCFLAGS="-D warnings"`)
  cover style, lints and public API documentation.
- `trunk build` and `trunk build --release` verify the browser bundle.
- Manual browser verification against a local static server checks layout,
  asset loading, fonts, offlining and interactive/accessibility states at
  desktop, tablet and mobile widths. See [`TESTING.md`](TESTING.md) for the
  procedure and current results.

## Known Limitations

- No bot, engine, calibrated ladder, lessons, coach dialogue, clocks, XP,
  streaks, rating or persistence.
- Draw claims by declared intended move are not implemented; claims are only
  for the current position via explicit UI buttons.
- Insufficient-material detection is Shakmaty's material test, not a complete
  dead-position detector.
- Learn and Review navigation items are disabled and labelled as later
  milestones; the coach card is static copy.
- Player strips show local two-sided roles and turn state; there is no account
  or rated opponent model.
- No backend, online play, telemetry or runtime third-party requests.
- There is no committed automated browser test harness; browser verification is
  a documented manual/scripted checklist.
