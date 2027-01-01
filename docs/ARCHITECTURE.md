# Architecture

This document describes the architecture that exists **today** at Engine
Browser Gates 1 and 2, merged into `feature/foundation` through PR #4 (merge
commit `9d67ff1cf2e30eeddb2efe93bf23cb102106df4f`), after Engine Core (PR #3,
merge commit `2cb73465ef7c0c0b2243fd09aad3f3abed1b9818`) and Rules & History. It
separates the implemented architecture clearly from design contracts for later
milestones; the full Engine Browser milestone is not complete. For file-level
detail see
[`PROJECT_STRUCTURE.md`](PROJECT_STRUCTURE.md); for major decisions see the
[ADRs](decisions/README.md).

## Scope Today

Caw & Check is a client-only Rust/Leptos/WebAssembly application. Rules &
History provides a working local board, Engine Core adds pure-Rust engine and
protocol crates, and Engine Browser Gates 1–2 add separate worker packaging and
a versioned browser transport contract. The app consumes protocol and wire
types but does not depend on `caw-and-check-engine`; the worker does not execute
engine search yet:

- a Cargo workspace with a browser app (`caw-and-check`), a pure domain crate
  (`caw-and-check-core`), a plain serializable protocol crate
  (`caw-and-check-engine-protocol`), a pure-Rust baseline engine
  (`caw-and-check-engine`), a versioned transport envelope crate
  (`caw-and-check-engine-wire`) and a separate worker package
  (`caw-and-check-engine-worker`);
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
- a pure-Rust baseline engine core: iterative-deepening alpha-beta/PVS,
  quiescence with check evasions, a fixed 4 MiB transposition table, move
  ordering, classical tapered evaluation, explicit limits/cancellation and a
  legal fallback move, using core as its only rules source;
- a versioned protocol (`PROTOCOL_VERSION = 1`) with plain serializable
  requests, responses, diagnostics, errors, stop reasons, validated
  `LevelId 1..=30` separate from `ProfileId`, and correlation fields for stale
  result rejection;
- a versioned wire envelope (`WIRE_VERSION = 1`) around protocol v1, with a
  `wasm32` `serde-wasm-bindgen` codec that serializes large integer types as
  JavaScript `BigInt`, structured-clone transport instead of JSON, and
  test-only `transport-probe` fixtures excluded from production bundles;
- a separate lazy-loaded dedicated module Web Worker package that sends a typed
  `Ready` handshake, validates envelope/version/message kinds, rejects
  unsupported messages, and in production answers search requests with
  `unsupported_message` because no search handler is implemented yet;
- an app-side lazy worker service (`src/engine/worker.rs`) that creates at most
  one module Worker on demand, tracks ready/busy/failed/disposed states and is
  not yet connected to `PlayState` or any UI;
- an engine profile registry containing only the unnumbered `preview-baseline`
  profile, with no character/coach data and no 30-level ladder;
- native tests for rules, history, draws, review, the UI play controller,
  engine core, protocol, wire envelope and vendored assets/licensing files; a
  native benchmark binary; and a development-only Playwright harness under
  `tests/browser/`;
- this documentation set, including ADR-0008 and ADR-0009.

It deliberately does **not** yet contain an engine search handler in the
worker, `ComputerSession`, preview computer-opponent UI, PlayState/UI
integration, pair-takeback integration, a numbered 30-level ladder, profile
calibration, lesson content, coach dialogue, clocks, XP/streak/rating
progression, persistence or a backend. Physical Android performance tests have
not been run, and the Samsung Galaxy A52s 5G has not been tested for this
milestone. Those are subsequent milestones; see [`ROADMAP.md`](ROADMAP.md).
RustyNNUE is research/reference only and is not integrated.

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

Worker path (not yet connected to App/PlayState)
  index.html ──► engine_worker_loader.js ──► engine_worker.js + engine_worker_bg.wasm
                                                  (dedicated module Worker; typed Ready)
  src/engine/worker.rs WorkerEngine ── lazy start() ──► one module Worker
        │                                                   ▲
        └── structured-clone WireEnvelope (BigInt, not JSON) ┘
            synthetic transport-probe fixtures exist only in test-feature builds
            production worker has no search handler

PlayState (src/play.rs)
  ├─► Game (core) ──► Position / Move / Square ──► shakmaty::Chess
  ├─► ReviewCursor (core) — read-only ply selection
  └─► selected / active square / promotion / confirm / about signals
```

- `index.html` loads the stylesheet and the Trunk-generated module script; the
  generated JavaScript instantiates the WebAssembly binary and calls `mount()`.
  It also declares the worker Rust target (`crates/engine-worker/Cargo.toml`,
  `data-bin="engine_worker"`, `data-type="worker"`, `data-loader-shim`), so
  Trunk emits `engine_worker_loader.js`, `engine_worker.js` and
  `engine_worker_bg.wasm`. The worker is not fetched or started by loading the
  production page.
- `src/main.rs` sets `console_error_panic_hook` and calls
  `caw_and_check::mount()`. On non-`wasm32` targets `mount()` is a no-op so
  native tests and tooling compile the library without a DOM. The
  `transport-probe` link call is guarded by both `feature = "transport-probe"`
  and `target_arch = "wasm32"`.
- `src/engine/worker.rs` is a browser-only service separate from `PlayState`.
  `WorkerEngine::start()` lazily creates a dedicated module Worker from the
  root-relative `/engine_worker_loader.js`, waits for a compatible typed
  `Ready`, allows one in-flight message, reports failure/disposal states and
  terminates the Worker on disposal or drop. No app code currently calls this
  service, and no search request/response handler, `ComputerSession`, preview
  opponent or takeback integration exists.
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
| `caw-and-check` (workspace root) | `Cargo.toml`, `src/` | Browser binary/library, Leptos views, `PlayState`, CSS and asset integration; root of the Cargo workspace and Trunk main target | `caw-and-check-core`, `leptos`, `console_error_panic_hook`; on `wasm32`: `caw-and-check-engine-protocol`, `caw-and-check-engine-wire`, `js-sys`, `wasm-bindgen`, `web-sys` |
| `caw-and-check-core` | `crates/chess-core/` | Pure-Rust piece identity and asset mapping, standard chess positions/moves/SAN/FEN, live games/history/draws, review cursor, and engine-supporting move-list/key/piece APIs | `shakmaty`, `arrayvec` |
| `caw-and-check-engine-protocol` | `crates/engine-protocol/` | Versioned plain serializable engine requests, responses, diagnostics, limits, scores, errors, stop reasons, `LevelId` and `ProfileId`; no rules, search or character data | `serde` (`serde_json` in tests) |
| `caw-and-check-engine` | `crates/engine/` | Pure-Rust baseline search/evaluation, fixed transposition table, profile registry, injectable clock/cancellation and native benchmark binary | `caw-and-check-core`, `caw-and-check-engine-protocol` |
| `caw-and-check-engine-wire` | `crates/engine-wire/` | Versioned browser/worker transport envelope around protocol v1 types, `wasm32` `BigInt`/structured-clone codec and test-only transport-probe fixtures | `caw-and-check-engine-protocol`, `serde`; on `wasm32`: `serde-wasm-bindgen`, `wasm-bindgen` |
| `caw-and-check-engine-worker` | `crates/engine-worker/` | Dedicated module Web Worker entry: typed `Ready` handshake, envelope validation/error replies and test-only probe echo; no chess search handler yet | on `wasm32`: `caw-and-check-engine-protocol`, `caw-and-check-engine-wire`, `console_error_panic_hook`, `js-sys`, `wasm-bindgen`, `web-sys` |

The browser app depends on protocol and wire types on `wasm32`, but not on
`caw-and-check-engine`; the worker also does not depend on the engine yet and
does not execute search. Engine Browser Gates 1–2 establish the worker
packaging and transport boundary only; engine search execution,
`ComputerSession`, preview computer mode, PlayState/UI integration and
pair-takeback integration remain future work. Future crates (curriculum, coach)
will be added only when their first real functionality arrives.

## Important Dependencies

| Dependency | Version | Role | License |
| --- | --- | --- | --- |
| [`leptos`](https://github.com/leptos-rs/leptos) | `0.8.23` (`csr` feature) | Reactive UI framework compiled to WebAssembly | MIT |
| [`console_error_panic_hook`](https://github.com/rustwasm/console_error_panic_hook) | `0.1.7` | Routes Rust panics to the browser console (app and `wasm32` worker) | MIT OR Apache-2.0 |
| [`shakmaty`](https://github.com/niklasf/shakmaty) | `0.31.0` | Standard chess rules, legal moves, SAN/FEN, FIDE-aware position equality and draw primitives; declared only by `caw-and-check-core` | GPL-3.0-or-later |
| [`arrayvec`](https://github.com/bluss/arrayvec) | `0.7.9` | Fixed-capacity `MoveList` storage in `caw-and-check-core` | MIT OR Apache-2.0 |
| [`serde`](https://github.com/serde-rs/serde) | `1.0.230` (`derive`) | Serialization derives for engine protocol types and the browser wire envelope | MIT OR Apache-2.0 |
| [`serde_json`](https://github.com/serde-rs/json) | `1.0.157` | Protocol/engine round-trip tests only (dev-dependency) | MIT OR Apache-2.0 |
| [`serde-wasm-bindgen`](https://github.com/RReverser/serde-wasm-bindgen) | `0.6.5` | `wasm32`-only Rust/JavaScript value codec for the wire envelope, with large integer types as `BigInt` | MIT |
| [`js-sys`](https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/js-sys) | `0.3.107` | `wasm32`-only JavaScript globals/function bindings for the app and worker | MIT OR Apache-2.0 |
| [`wasm-bindgen`](https://github.com/wasm-bindgen/wasm-bindgen) | `0.2.130` | `wasm32`-only Rust/JavaScript bindings for app, wire and worker | MIT OR Apache-2.0 |
| [`web-sys`](https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/web-sys) | `0.3.107` | `wasm32`-only `Worker` APIs in the app and `DedicatedWorkerGlobalScope`/`MessageEvent` in the worker | MIT OR Apache-2.0 |
| [`caw-and-check-core`](../crates/chess-core/Cargo.toml) | workspace `0.1.0` | Local pure-Rust domain/rules crate | GPL-3.0-or-later |
| [`caw-and-check-engine-protocol`](../crates/engine-protocol/Cargo.toml) | workspace `0.1.0` | Local plain data contract between app, wire, engine and worker | GPL-3.0-or-later |
| [`caw-and-check-engine`](../crates/engine/Cargo.toml) | workspace `0.1.0` | Local pure-Rust baseline engine implementation | GPL-3.0-or-later |
| [`caw-and-check-engine-wire`](../crates/engine-wire/Cargo.toml) | workspace `0.1.0` | Local versioned transport envelope and browser codec | GPL-3.0-or-later |
| [`caw-and-check-engine-worker`](../crates/engine-worker/Cargo.toml) | workspace `0.1.0` | Local lazy dedicated Web Worker package | GPL-3.0-or-later |

Build tooling: Rust 1.100.1 with the `wasm32-unknown-unknown` target and Trunk
0.22.3. Trunk runs `cargo build --target wasm32-unknown-unknown`, invokes
`wasm-bindgen` to generate JavaScript glue and the WebAssembly binary, processes
`index.html` and copies assets. For the worker target it emits the loader shim
and binding files under stable names: `dist/engine_worker_loader.js`,
`dist/engine_worker.js` and `dist/engine_worker_bg.wasm`. Transitive crates are
locked in `Cargo.lock`; full third-party notices are in
[`../THIRD_PARTY_NOTICES.md`](../THIRD_PARTY_NOTICES.md).

No probability model, persistence library or router is present. The engine,
protocol and wire libraries compile natively and are checked for
`wasm32-unknown-unknown`; the worker package is checked for
`wasm32-unknown-unknown` and bundled by Trunk. The app crate has no direct
`shakmaty` or engine dependency, and the worker has no engine dependency yet.
The development-only Playwright harness (`tests/browser/`) uses
`@playwright/test 1.66.1` and is not shipped. RustyNNUE is not a dependency.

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

## Engine Core and Browser Transport Architecture

Engine Core (merged) provides the pure engine and protocol crates behind a
replaceable boundary. Engine Browser Gates 1–2 (merged into `feature/foundation`
through PR #4, merge commit `9d67ff1cf2e30eeddb2efe93bf23cb102106df4f`) add the
wire envelope and worker package; engine search is not yet connected to the
worker:

```text
caw-and-check app (wasm32)          caw-and-check-engine-worker (wasm32)
  WorkerEngine service                Ready handshake / error replies
         │                                      │
         └──────────► caw-and-check-engine-wire ◄┘  (WIRE_VERSION = 1, serde-wasm-bindgen
                      envelope + BigInt codec       BigInt codec, structured clone, no JSON)
                                  │
                                  ▼
                      caw-and-check-engine-protocol  ◄──  caw-and-check-engine
                      (plain serde types, v1)            (search, eval, TT, profiles)
                                                                   │
                                                                   ▼
                                                          caw-and-check-core
                                                          (Shakmaty rules only)
```

The app and worker use protocol and wire types, but neither depends on
`caw-and-check-engine` yet; the engine stays behind the protocol for later
search-handler wiring.

- **Protocol (`crates/engine-protocol`):** `SearchRequest` carries protocol
  version, request id, generation, game id, live ply, current FEN, history
  Zobrist keys (chronological, non-empty, length exactly `ply + 1`, ending at
  the root position), `ProfileId`, optional limit overrides and an optional
  seed. `SearchResponse` echoes protocol version, request id, generation, game
  id and ply, then holds either a `SearchResult` or a structured `EngineError`.
  `PROTOCOL_VERSION = 1`.
  `LevelId` validates `1..=30`; `ProfileId` validates lowercase ids of up to 64
  characters; `MAX_SEARCH_DEPTH = 32` is an abuse/stack bound. `SearchStopReason`,
  `Score` (`Centipawns` or `Mate`), `SearchDiagnostics` and `EngineErrorCode`
  are serializable. There are no rules or character types in this crate.
- **Core support APIs:** `MoveList` (fixed capacity 271, `arrayvec`-backed),
  `Position::legal_moves_list`, `Position::pieces`,
  `Position::is_insufficient_material`, Zobrist `Position::position_key`
  (`Zobrist64`, `EnPassantMode::Legal`), `Position::play_generated` (release
  unchecked; debug-asserted legal; caller must use a move generated for that
  exact position) and `Game::positions`. Rules semantics remain those of
  `caw-and-check-core`/Shakmaty.
- **Engine (`crates/engine`):** depends only on core and protocol. Search
  validates the protocol version, FEN and history keys (including length
  `ply + 1` and final key match) before resolving limits against the selected
  profile, then runs iterative-deepening alpha-beta/PVS with quiescence
  (including check evasions), a fixed power-of-two transposition table (4 MiB
  budget, rounded down to a power-of-two slot count; full-key checked,
  generation-tagged, halfmove-clock matched and repetition-context
  fingerprinted), MVV-LVA/killer/history ordering and a classical tapered
  evaluation (material, mirrored piece-square tables, bishop pair,
  doubled/isolated pawns, tempo). TT score cutoffs require a matching
  repetition context, but cached moves are still probed for ordering across
  contexts. PV extraction also verifies the halfmove clock and repetition
  context at each followed move, updating context after reversible or
  irreversible moves and stopping on a mismatch. `Clock` and
  `CancellationToken` are injected traits; `SystemClock` is native-only so the
  engine and protocol libraries compile for `wasm32-unknown-unknown`.
- **Draw/terminal policy:** inside search, threefold repetition and halfmove
  clock ≥ 100 are optional zero-score claim actions for the side to move; the
  side may decline and continue searching legal moves. Fivefold repetition,
  halfmove clock ≥ 150 and insufficient material are automatic draws that score
  zero immediately, except that checkmate takes precedence (including when a
  quiet mating move crosses a 50/75-move threshold). At the root, no legal move
  (checkmate/stalemate), insufficient material, halfmove clock ≥ 150 or
  fivefold repetition is terminal and returns no move. Claimable draws at the
  root are not terminal, but the root never returns or executes a draw-claim
  action and searches legal moves only. The search scores checkmate relative to
  root ply and reports `Mate` moves from the root side's point of view.
- **Limits and fallback:** maximum depth, maximum nodes, soft time (between
  iterations), hard time (inside search) and cooperative cancellation are
  enforced. Zero budgets or early cancellation return the deterministic first
  legal move with a matching stop reason. The node limit is never exceeded.
  Invalid requests return structured error responses without panicking.
- **Profiles:** the built-in registry contains only the unnumbered
  `preview-baseline` profile (`max_depth 8`, `max_nodes 1,500,000`,
  `soft_time_ms 400`, `hard_time_ms 1,200`). Request limits override profile
  defaults; explicit zeros are real zero budgets. There is no 30-level ladder,
  no character data and no rating field. RustyNNUE remains research/reference
  only and is not integrated.
- **Performance snapshot:** native release benchmarks at depth 6 completed all
  six sample positions in roughly 1–376 ms (about 1.0–1.85M nodes/second on the
  recorded machine); depth 7 kiwipete took about 1.8 s / 2.67M nodes. WebAssembly
  compilation is verified, but browser runtime speed is not yet measured. See
  [ADR-0008](decisions/0008-engine-core-protocol-and-profile-boundaries.md) for
  the full table and caveats.

### Browser worker and transport (Gates 1–2)

Engine Browser Gates 1–2 implement the packaging and transport boundary only:

- **Wire envelope (`crates/engine-wire`):** `WIRE_VERSION = 1` wraps
  unchanged protocol v1 payloads in a `WireEnvelope` with `wire_version`,
  `kind` (`ready`, `search_request`, `search_response` or `error`), optional
  protocol version/request/response/error payloads and (only with
  `transport-probe`) a `probe_marker`. `WireErrorCode` distinguishes
  `unsupported_wire_version`, `unsupported_message`, `malformed_message` and
  `serialization_failed`. On `wasm32`, `codec::encode`/`decode` use
  `serde-wasm-bindgen` with large integer types serialized as JavaScript
  `BigInt` and maps kept as plain objects; messages cross `postMessage` by
  structured clone, never JSON. The crate depends on protocol and
  serialization only, never on a concrete engine.
- **Test-only transport probe:** the `transport-probe` feature exposes six
  synthetic boundary fixtures (0, 1, 2^53−1, 2^53, 2^63 and `u64::MAX`) that
  echo `u64` fields through the real codec. It is enabled only in
  `tests/browser/fixtures/transport_probe.html` builds and must be absent from
  production app and worker bundles.
- **Worker package (`crates/engine-worker`):** Trunk builds `engine_worker` as
  a `data-type="worker"` module worker with loader shim and `web` bindgen
  target, emitting the stable files `engine_worker_loader.js`,
  `engine_worker.js` and `engine_worker_bg.wasm`. The worker installs one
  `onmessage` handler, posts a typed `Ready` envelope (`wire_version: 1`,
  `protocol_version: 1`), rejects unsupported envelope versions and message
  kinds with structured transport errors, and does not include a chess search
  handler: production `SearchRequest` messages receive
  `unsupported_message` / `"engine search is not implemented in this worker
  build"`. With `transport-probe` it returns synthetic responses instead.
- **App service (`src/engine/worker.rs`):** `WorkerEngine` is constructed
  inertly; `start()` lazily creates at most one dedicated module `Worker` from
  `/engine_worker_loader.js`, waits for the typed `Ready` handshake with
  matching protocol version, tracks `Absent`/`Starting`/`Ready`/`Busy`/
  `Failed`/`Disposed`, permits one message in flight, fails closed on worker
  errors or malformed messages, and terminates the Worker on `dispose()` or
  drop. It is not stored in reactive signals, not called by the app UI and
  currently has no caller in `PlayState`. There is no main-thread fallback.
- **Deployment requirements:** root deployment only (worker URLs are
  root-relative); JS served as `text/javascript`, Wasm as `application/wasm`;
  no COOP/COEP or SharedArrayBuffer required. Because the worker filenames are
  unhashed, production hosts must revalidate them rather than marking them
  immutable. Not yet implemented in this milestone: engine search execution,
  `ComputerSession`, preview computer mode, `PlayState`/UI integration and
  pair-takeback integration.

## Build and Asset Pipeline

1. `index.html` declares the Trunk CSS link (`styles/main.css`), a `copy-dir`
   for `assets/`, and `copy-file` directives for `LICENSE` and
   `THIRD_PARTY_NOTICES.md`. It also declares the root Rust app target and the
   `engine_worker` Rust worker target (`data-type="worker"`,
   `data-loader-shim`, `data-bindgen-target="web"`).
2. `Trunk.toml` sets `target = "index.html"`, `dist = "dist"`, serves on
   `127.0.0.1:8080` and watches `src`, `crates/chess-core/src`,
   `crates/engine-protocol/src`, `crates/engine-wire/src`,
   `crates/engine-worker/src`, the protocol/wire/worker `Cargo.toml` files,
   `Cargo.toml`, `Cargo.lock`, `styles`, `assets`, `index.html`, `LICENSE` and
   `THIRD_PARTY_NOTICES.md`.
3. `trunk build` produces a debug Wasm bundle in `dist/`; `trunk build --release`
   produces the optimized release bundle. Both include hashed app assets plus
   the stable `engine_worker_loader.js`, `engine_worker.js` and
   `engine_worker_bg.wasm` files, and are generated artifacts ignored by Git.
   `trunk build tests/browser/fixtures/transport_probe.html --dist dist-test`
   builds the test-only probe fixture (and its release equivalent is
   `trunk build tests/browser/fixtures/transport_probe.html --dist dist-test --release`).
4. Assets are referenced by browser-relative paths such as
   `assets/pieces/sahne/wk.svg`; CSS fonts use root-relative
   `/assets/fonts/...`. Deploy `dist/` at the site root and configure
   revalidation for the unhashed worker files.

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
  state from history and bot strength from coach identity; 30-level product
  direction and internal-only rating hypotheses. Live/review separation and
  character-free engine profiles are implemented; roster/dialogue remain
  design contracts.
- [ADR-0006](decisions/0006-shakmaty-rules-and-draws.md): Shakmaty in the core
  crate for rules, FIDE-aware position equality and draws, with documented
  claim limitations.
- [ADR-0007](decisions/0007-history-review-takeback.md): authoritative live
  `Game`, read-only `ReviewCursor`, explicit takeback/new-game confirmation and
  local-only history UI.
- [ADR-0008](decisions/0008-engine-core-protocol-and-profile-boundaries.md):
  custom pure-Rust baseline engine behind a versioned protocol and profile
  boundary, core as the only rules source, replaceable kernel and RustyNNUE
  deferred to research/reference.
- [ADR-0009](decisions/0009-browser-worker-and-bigint-transport.md): separate
  lazy Trunk-built module Worker, versioned `engine-wire` envelope with
  `BigInt` structured-clone transport, test-only probes, deployment/cache
  requirements and approved terminate/recreate cancellation direction.
  Packaging and transport are implemented for Engine Browser Gates 1–2; engine
  search, `ComputerSession`, UI integration and Android validation remain
  unimplemented.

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

These are design agreements that guide upcoming work. Beyond the Engine Core
protocol/engine crates, the Engine Browser Gates 1–2 worker packaging/transport
contract and the static coach card, no corresponding engine search handler,
computer-opponent UI, numbered ladder or dialogue engine has been implemented
yet.

### Bot strength and coach identity

Only one coach, Rook, is represented today — as static SVG artwork and copy.
Future milestones will keep independent concepts:

```text
difficulty level (LevelId 1..=30) ──► ProfileId / Profile        (chess strength)
roster mapping                    ──► CharacterId / CoachProfile  (voice, art, moods)
coach events + engine facts       ──► dialogue selection         (what is said)
```

The engine knows a profile's search and decision configuration, never the
bird's name; the protocol and engine crates already contain no character data.
The coach will receive typed, already-classified events and facts; it will
never choose a legal move or alter an evaluation. For v1 there are **30
distinct difficulty profiles** and one crow coach, Rook, intended to map to all
30 levels; Level 30 carries the long-term ambition of a genuine
Grandmaster-level challenge. Any Caw rating is an internal strength hypothesis
only and is never displayed as a verified rating or FIDE rating. A later roster
map can associate levels with other characters without changing engine code. No
30-level ladder, calibration suite, dialogue bank or character roster is
implemented yet.

### Browser engine worker and preview computer mode (Gates 1–2 merged)

Engine Browser Gates 1–2, merged into `feature/foundation` through PR #4 (merge
commit `9d67ff1cf2e30eeddb2efe93bf23cb102106df4f`), implement separate worker
packaging, the versioned wire envelope/`BigInt` codec and the dev-only
Playwright harness for packaging and transport. The remaining milestone work is
**not yet implemented**: the engine search handler in the worker,
`ComputerSession`, the preview computer mode (human White, computer Black,
unnumbered, no rating or ladder position), `PlayState`/UI integration and
explicit pair-takeback semantics. The intended contract remains worker-only
execution with **no main-thread fallback**, no COOP/COEP or SharedArrayBuffer
requirement, termination for external cancellation, rejection of stale
responses using protocol correlation fields, and fixed worker memory bounds
including the engine's transposition table. Local practice remains the default
mode.

Physical Android performance testing remains unimplemented; the Samsung Galaxy
A52s 5G has not been tested for this milestone. Any future physical-device run
must record exact model, RAM, Android build, Chrome version, thermal and
battery conditions and must not be used to claim low-end support. Current
automated browser evidence covers Playwright-managed Chromium, Playwright-managed
Firefox and installed Microsoft Edge only; installed Google Chrome was
unavailable.

### Persistence, clocks and rated play

The current game is in memory only. Clocks, rated status, accounts and
browser-local persistence are not implemented. `unrated_practice` exists so a
future rated mode has an explicit signal from the start; today it only marks a
takeback in local practice and resets on a new game.

## Testing and Verification

- `cargo test --workspace` runs app `PlayState` and board keyboard/roving
  helper unit tests, core unit tests, rules and history integration tests,
  asset/license integration tests, protocol tests, wire-envelope tests, engine
  unit tests and engine integration tests (93 tests at Engine Browser Gates
  1–2).
- `cargo check -p caw-and-check --features transport-probe` verifies the native
  root app compiles with the probe feature (the call is guarded to `wasm32`).
- `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and
  strict `cargo doc --workspace --no-deps` (with `RUSTDOCFLAGS="-D warnings"`)
  cover style, lints and public API documentation.
- `cargo check --target wasm32-unknown-unknown -p caw-and-check-engine-protocol -p caw-and-check-engine --lib`
  verifies the pure engine/protocol libraries compile without a native clock.
  The wire and worker crates are also checked for `wasm32-unknown-unknown` with
  and without `transport-probe`.
- `cargo run --release -p caw-and-check-engine --bin engine-bench` records
  native benchmark evidence; it is a development tool, not bundled.
- `trunk build` and `trunk build --release` verify the browser bundle and its
  stable worker files. The two probe-fixture builds with
  `tests/browser/fixtures/transport_probe.html` verify the test-only feature
  bundle.
- The dev-only Playwright harness in `tests/browser/` runs 6 tests against
  three projects (Playwright-managed Chromium, Playwright-managed Firefox and
  installed Microsoft Edge), giving 18 passed per artifact set for both debug
  and release builds in the recorded local Windows run. Installed Google Chrome
  was unavailable and the Samsung Galaxy A52s 5G has not been tested. The
  GitHub Actions CI workflow is configured to run the same tests with managed
  Chromium and Firefox only (12 per artifact set); it does not use installed
  Chrome or Edge. These tests cover worker packaging, production/probe
  isolation and `BigInt` transport boundaries, not a computer opponent.
- Manual browser verification against a local static server still checks
  layout, asset loading, fonts, offlining and interactive/accessibility states
  at desktop, tablet and mobile widths. The last UI browser pass was Rules &
  History. See [`TESTING.md`](TESTING.md) for the procedure and current
  results.

## Known Limitations

- The baseline engine and protocol exist as pure crates; the separate worker
  package and wire envelope exist, but the app does not depend on
  `caw-and-check-engine`, the worker has no search handler, and there is no
  `ComputerSession`, preview computer opponent, numbered 30-level ladder,
  calibration, lessons, coach dialogue, clocks, XP, streaks, rating or
  persistence. Engine Browser Gates 1–2 are not the complete Engine Browser
  milestone.
- Draw claims by declared intended move are not implemented; claims are only
  for the current position via explicit UI buttons. The engine models
  claimable threefold/50-move draws as optional zero-score actions at internal
  search nodes, but its root search never claims a draw or returns a claim
  action even when the current root position is claimable.
- Insufficient-material detection is Shakmaty's material test, not a complete
  dead-position detector.
- Learn and Review navigation items are disabled and labelled as later
  milestones; the coach card is static copy.
- Player strips show local two-sided roles and turn state; there is no account
  or rated opponent model.
- No backend, online play, telemetry or runtime third-party requests.
- The committed browser harness is development-only and currently covers worker
  packaging and transport; broader UI regression coverage remains a manual
  checklist.
