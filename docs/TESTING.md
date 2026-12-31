# Testing and Verification

This document explains how Caw & Check is tested today, the exact commands to
reproduce those checks, and what is not yet covered. Update it whenever tests
or verification procedures change.

## Test Categories

| Category | What it checks | Where |
| --- | --- | --- |
| Core unit tests (8) | Piece-set path mapping is unique for all 12 pieces, paths are local `.svg` paths, display names are readable; algebraic square parsing/rejection; position equality ignores move counters and distinguishes legally capturable en passant rights; `MoveList`/`legal_moves_list`/`play_generated`/`pieces` match checked operations; `position_key` matches repetition equality and legal en passant | `crates/chess-core/src/pieces.rs`, `crates/chess-core/src/position.rs` |
| Core rules integration tests (12) | Standard perft counts; kingside/queenside castling and all castling legality/rights cases; en passant capture, expiry and pinned en passant; promotion choices and capture notation; check/checkmate/stalemate; insufficient-material cases; SAN disambiguation/captures; FEN round-trip and en passant notation | `crates/chess-core/tests/rules.rs` |
| Core history/draw integration tests (13) | FIDE repetition equality/hashing for counters/en passant/castling; SAN/snapshot records; clamped read-only review cursor; takeback truncation and unrated flag; takeback from checkmate; stale move rejection; threefold claim and count restoration after takeback; fivefold automatic draw; 50-move claim and 75-move automatic draw; checkmate precedence over 75-move draw; insufficient-material FEN start; rejected claims; promotion history | `crates/chess-core/tests/history.rs` |
| App unit tests (10) | `PlayState` (8): selection/legal targets and live move updates; review navigation read-only isolation; active-square tracking across moves/review/takeback/reset; explicit promotion choice; cancellation restores destination without playing the move; check/checkmate king-square highlighting; takeback confirmation/unrated marking; status text for ongoing/checkmate/draw. Board helpers (2): arrow-key movement/clamping at board edges; roving tabindex exposes exactly one tabbable square | `src/play.rs`, `src/board.rs` |
| Asset/license integration tests (6) | All 12 Sahne SVGs exist with original `viewBox="0 0 100 100"` and no remote references; MIT-0 license is preserved; `Untitled.png` is a real PNG with 517 × 609 dimensions; shell/license assets exist and are non-empty; `LICENSE` and `THIRD_PARTY_NOTICES.md` are copied by Trunk and embedded in the About dialog; runtime sources (`src/`, `styles/`) contain no `http://` or `https://` URLs | `tests/foundation_assets.rs` |
| Protocol tests (4) | `LevelId` restricted to 1–30 (including JSON rejection of 31); `ProfileId` validation and string serialization; request/success-response JSON round-trip with a structurally valid `ply`/`history_keys` shape; error response preserves request/generation/game/ply identity | `crates/engine-protocol/src/lib.rs` |
| Engine unit tests (18) | Evaluation colour symmetry, material monotonicity/bishop pair and tempo bonus; built-in registry contains only unnumbered `preview-baseline`; numbered levels 1–30 supported by the model; duplicate ids/levels and invalid defaults rejected; request overrides and explicit zeros; mate score TT adjustment/conversion; repetition count cap; repetition-context suffix relevance; optional claimable draws for winner/loser; automatic draws and checkmate precedence; stale-context bound rejection and matching-context cutoff; PV extraction rejection of mismatched context/halfmove and context updates across reversible/irreversible moves; TT allocation bound/zero-disable, generation/full-key verification, context field and depth replacement | `crates/engine/src/eval.rs`, `profile.rs`, `search.rs`, `tt.rs` |
| Engine integration tests (19) | Mate-in-one; quiet-move checkmate precedence at halfmove 99/149; KQK forced mate; free-piece capture; queen promotion; legal balanced start position; zero depth/node/soft/hard budgets return legal fallback; cancellation before/during search; hard and soft fake-clock deadlines; node ceiling never exceeded; determinism across engine reuse/fresh engine/TT disabled; terminal positions (checkmate, stalemate, insufficient material, 75-move, fivefold root); claimable root draws with structurally valid histories; same FEN reached by different move sequences (fivefold terminal vs threefold claimable); repetition-history search with TT on/off agreement; 50-move avoidance; invalid history lengths (`ply` mismatch and `u32::MAX`) and other structured invalid-request errors/recovery | `crates/engine/tests/engine.rs` |
| Format check | Rust code matches `rustfmt` | `cargo fmt --all -- --check` |
| Lint check | Workspace has no warnings under Clippy across all targets | `cargo clippy --workspace --all-targets -- -D warnings` |
| Documentation build | Public Rust API docs build without dependency docs and with warnings denied (including missing docs) | `$env:RUSTDOCFLAGS = "-D warnings"; cargo doc --workspace --no-deps` |
| Wasm library check | Protocol and engine libraries compile for `wasm32-unknown-unknown` without native-only clock code; not yet bundled into the app | `cargo check --target wasm32-unknown-unknown -p caw-and-check-engine-protocol -p caw-and-check-engine --lib` |
| Native engine benchmark | Development measurement of fixed positions, node counts, durations, scores and PVs; not a correctness gate and not bundled | `cargo run --release -p caw-and-check-engine --bin engine-bench` |
| Browser bundle builds | Trunk compiles the Wasm app and produces a loadable static bundle in debug and release modes, including copied `LICENSE` and `THIRD_PARTY_NOTICES.md` | `trunk build`, `trunk build --release` |
| Manual/scripted browser verification | Layout, asset loading, fonts, responsive behaviour, interactive play/review/draw/takeback/dialog states, accessibility labels and console/network health in a real browser | Checklist below |

There is still no browser worker, computer-opponent UI, numbered ladder,
calibration, lesson, persistence or committed automated browser harness. Pure
chess logic additions belong in native tests in `caw-and-check-core`; engine
logic belongs in `crates/engine` tests plus protocol round-trip tests;
controller logic belongs in `src/play.rs` tests; UI interactions should add
automated tests where practical.

## Prerequisites

- Rust 1.100.1 verified (edition 2024 requires Rust 1.85+).
- `wasm32-unknown-unknown` target installed.
- Trunk 0.22.3.
- A modern browser for manual/scripted checks (foundation verification used
  Microsoft Edge 159; Rules & History verification used a Playwright-controlled
  Chromium browser).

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
$env:RUSTDOCFLAGS = "-D warnings"
cargo doc --workspace --no-deps
cargo check --target wasm32-unknown-unknown -p caw-and-check-engine-protocol -p caw-and-check-engine --lib
trunk build
trunk build --release
```

`RUSTDOCFLAGS` persists for the rest of the PowerShell session; start a fresh
shell if you need to clear it.

Optional focused commands:

```powershell
# Only the pure domain crate tests (unit + rules + history)
cargo test -p caw-and-check-core

# Only the protocol / engine tests
cargo test -p caw-and-check-engine-protocol
cargo test -p caw-and-check-engine

# Native release benchmark (development only; fixed sample positions)
cargo run --release -p caw-and-check-engine --bin engine-bench
cargo run --release -p caw-and-check-engine --bin engine-bench -- --depth 7 --soft 10000 --hard 20000 --nodes 3000000

# Only the app controller tests
cargo test -p caw-and-check --lib

# Only the vendored-asset/license integration tests
cargo test -p caw-and-check --test foundation_assets

# Open generated Rust API docs after building them
cargo doc --workspace --no-deps --open
```

`trunk build --release` optimizes the Wasm bundle and writes the deployable
site to `dist/`. Neither `target/` nor `dist/` is committed.

## Current Results (Engine Core Milestone)

Recorded on 2026-12-31 on Windows 11 Pro (build 26200), AMD Ryzen 7 6800H
(8 cores/16 logical threads, 3.2 GHz max), 15.2 GB usable RAM, Rust 1.100.1,
Cargo 1.100.1 and Trunk 0.22.3 (correctness revision of the Engine Core
milestone):

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | Passed with no diff |
| `cargo test --workspace` | **90 passed, 0 failed** — 10 app unit tests (8 `PlayState`, 2 board keyboard/roving helpers), 6 asset/license integration tests, 8 core unit tests, 12 rules integration tests, 13 history/draw integration tests, 4 protocol tests, 18 engine unit tests, 19 engine integration tests, 0 doc tests |
| `cargo clippy --workspace --all-targets -- -D warnings` | Passed, no warnings |
| `$env:RUSTDOCFLAGS = "-D warnings"; cargo doc --workspace --no-deps` | Passed, no warnings |
| `cargo check --target wasm32-unknown-unknown -p caw-and-check-engine-protocol -p caw-and-check-engine --lib` | Passed |
| `trunk build` | Succeeded; wrote debug bundle to `dist/` with copied `LICENSE` and `THIRD_PARTY_NOTICES.md` |
| `trunk build --release` | Succeeded; wrote release bundle to `dist/` |

The engine's TT score cutoffs are guarded by position key, halfmove clock and
a repetition-context fingerprint; cached moves are still probed for ordering
across contexts, while PV extraction follows only entries whose halfmove clock
and repetition context match the current path. Claimable threefold/50-move
draws are optional zero-score actions at internal search nodes, while
fivefold/75-move/insufficient-material
draws are automatic unless checkmate takes precedence. The root never claims a
draw or returns a claim action; claimable root requests return a legal move.

Native engine benchmark observations (default 4 MiB table budget; actual
allocation 2,621,440 bytes / 65,536 entries after power-of-two rounding, release
build, single-threaded; full table and caveats in
[ADR-0008](decisions/0008-engine-core-protocol-and-profile-boundaries.md)):

| Position | Depth 6 time / nodes | Depth 7 time / nodes |
| --- | --- | --- |
| startpos | 39 ms / 60,757 | 269 ms / 448,354 |
| kiwipete | 376 ms / 558,808 | 1,790 ms / 2,671,527 |
| scholar's mate in 1 | 121 ms / 223,449 | 478 ms / 856,834 |
| middlegame | 359 ms / 575,643 | 2,346 ms / 2,271,645 |
| pawn endgame | 1 ms / 4,689 | 6 ms / 12,319 |
| queen endgame | 13 ms / 42,679 | 272 ms / 394,790 |

Depth 6 used CLI defaults (soft 60 s / hard 120 s / 10M nodes); depth 7 used
soft 10 s / hard 20 s / 3M nodes. All positions completed the requested depth.
Throughput was roughly 0.97–1.85M nodes/second natively; browser/WebAssembly
runtime speed was not measured in this milestone. Depth 7 kiwipete exposed a
truncated PV caused by direct-mapped table eviction (move and score remain
valid; PV completeness is not guaranteed).

**Browser verification note:** Engine Core changed no browser UI or Wasm app
code, so the browser scenarios below were **not** re-run for this milestone;
debug and release Trunk builds were re-run successfully. The browser results
recorded next are from the Rules & History milestone and remain the latest UI
browser verification.

### Browser verification results (Rules & History; latest UI run)

Browser verification was run against a local static server serving `dist/` in
a Playwright-controlled Chromium browser at four viewports: desktop
**1440 × 1100**, tablet **820 × 1100**, mobile **390 × 844** and minimum-width
**320 × 844**. All interactive scenarios below passed at the 1440 px baseline,
with keyboard focus order, promotion Escape cancellation/focus restoration and
post-cancel playability repeated at all four viewports. Full-page captures
measured exactly 1440, 820, 390 and 320 px wide (no horizontal overflow); the
390 and 320 px promotion modals fit inside their viewports (352 px and 282 px
wide respectively). Console output had 0 errors and only Trunk's benign
`integrity` preload warnings described below; all 20 sampled network requests
were same-origin.

### Verified interactive scenarios

- **Initial board:** 64 `gridcell` buttons in 8 rows with only the active `a8`
  square in the page Tab order (`tabindex=0`; all other squares `-1`), 32
  pieces with correct accessible names (Black at top, White at bottom),
  read-only FEN matching the standard starting position, `0 moves`, no claim
  bar, New game and Take back disabled on a fresh board.
- **Keyboard focus order:** at 1440 px, Tab moves from the skip link to Play,
  About & licenses and then directly to active square `a8`; at 820/390/320 px
  the order is skip link, About & licenses, then `a8`. ArrowRight moves focus
  and the active tab stop to `b8`; Tab exits the board to the next control
  (FEN textarea on a fresh board) without visiting another square, and
  Shift+Tab returns directly to `b8`. With a game in progress, Tab exits to
  `Take back move` and Shift+Tab returns to the same active square.
- **Move by click:** selecting e2 highlights e4 (and e3) as legal targets;
  moving to e4 updates the board, adds `1. e4` to the move list, updates FEN to
  `rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1`, and shows
  `Black to move`; active focus becomes e4 and remains the board's single Tab
  stop.
- **Move by keyboard:** clicking e2 selects it; ArrowUp twice moves focus and
  the active tab stop to e4 (label includes `legal move`); Enter plays e4 and
  focus stays on the e4 destination. On Black's reply, clicking e7 and using
  ArrowDown twice then Space also selects and plays e5, leaving focus on e5.
- **Promotion modal:** the pawn-capture sequence reaching a8 opens a native
  `<dialog>` named `Choose a promotion` with the description `White pawn
  reaches a8. Pick a piece to finish the move.` and Q/R/B/N/Cancel buttons
  reusing Sahne piece SVGs. Queen receives focus on open (via mouse or
  keyboard); Tab/Shift+Tab cycle within Queen, Rook, Bishop, Knight and Cancel
  without reaching the inert page behind it. Escape closes the dialog, leaves
  the pawn unmoved (FEN unchanged), clears selection, restores focus to `a8`
  and leaves the board playable (b2-b4 then succeeds). Reopening with the mouse
  and clicking Cancel behaves the same. Reopening by keyboard and choosing
  Knight records `bxa8=N`, places a White knight on a8, returns focus to `a8`
  and leaves the board playable (Black then plays a7-a6).
- **Checkmate highlighting:** playing Fool's mate (`1. f3 e5 2. g4 Qh4#`) shows
  `Checkmate — Black wins` and `Game over`, disables board moves, and highlights
  e1 with the accessible label `e1, White king, king in check`.
- **Review navigation:** clicking `Previous move` during a game moves the board
  to the historical position and shows the read-only review banner; returning
  to the board with Shift+Tab lands on the preserved active square (e5, shown
  as `read-only review`), proving review navigation does not reset the active
  tab stop. Return to live restores interactivity and Nf3 plays.
- **Takeback:** opening Take back shows a native confirmation with the SAN of
  the last move; Cancel or Escape leaves the game unchanged; confirming removes
  the move, truncates history, adds the `Unrated practice` badge in the header,
  status and explanatory note, restores the prior side to move and preserves
  the active board square.
- **Takeback after a claimed draw:** after a threefold draw claim, takeback
  removes the last move, clears `Game over`, restores an ongoing position (7
  moves, Black to move) and keeps the unrated-practice badge.
- **New local game:** confirmation explains the reset cannot be undone;
  confirming clears the board, move list, unrated badge and dialog, returns to
  the starting FEN and resets the active board square/tab stop to `a8`; the New
  game action disables again at a clean start.
- **Draw claim:** playing the four-ply knight cycle `Nf3 Nf6 Ng1 Ng8` twice
  (8 plies) brings the starting position up for the third time and offers
  `Claim draw · threefold repetition`; claiming shows
  `Draw — threefold repetition` with `Game over` and removes the claim button.
- **About & licenses:** the top-bar action opens a native modal with project and
  GPL information, third-party notices and local file links; Escape and the
  Close button both dismiss it. The copied `LICENSE` and
  `THIRD_PARTY_NOTICES.md` are served from `dist/`.
- **Responsive layout:** desktop shows primary nav and side-by-side side
  column; tablet hides primary nav, shows fixed mobile bottom nav, moves the
  side column below the board stage with its panels in two columns and the FEN
  full-width; mobile and 320 px show a single column with no horizontal
  overflow and content clearing the fixed bottom nav. The promotion dialog also
  fits within the 390 px and 320 px viewports.

## Manual Browser Verification Checklist

Start the dev server:

```powershell
trunk serve --address 127.0.0.1 --port 8080
```

Open <http://127.0.0.1:8080> in a browser with developer tools available.

### Required checks

- [ ] **Title and shell copy:** page title is
      `Caw & Check — Learn the game. Outsmart the bird.`; the stage says
      `Your move.`; the badge says `Local practice` (or `Unrated practice`
      after a takeback); the footer and coach note state that bots, lessons,
      coach dialogue and persistence are not implemented.
- [ ] **Board:** exactly 64 square buttons in 8 `role="row"` rows and 32 pieces
      in the starting position (Black at top, White at bottom, queens on
      d1/d8); each square has an accessible label with square and piece/state.
      Only one square has `tabindex="0"` (initially a8), all others have
      `tabindex="-1"`; arrow keys move focus and update the active tab stop,
      Enter and Space activate the focused square, Tab leaves the board to the
      next control and Shift+Tab returns to the active square.
- [ ] **Piece assets:** the network panel shows local files under
      `assets/pieces/sahne/` (`wb`, `wk`, `wn`, `wp`, `wq`, `wr`, `bb`, `bk`,
      `bn`, `bp`, `bq`, `br` as `.svg`); no piece image is broken. Player strip
      avatars reuse the knight SVG and the promotion dialog reuses pieces.
- [ ] **Analysis image:** `assets/Untitled.png` loads at natural size
      517 × 609 and is rendered with matching aspect ratio; no cropping or
      fixed-height container distorts it.
- [ ] **Fonts:** Fredoka (brand, titles) and Nunito (body) load from
      `assets/fonts/` and no request goes to a third-party host.
- [ ] **Legal moves:** click and keyboard selection highlight legal targets;
      captures, castling, en passant and Q/R/B/N promotions apply correctly and
      update SAN, move list, FEN and status.
- [ ] **Promotion dialog:** promotion opens a native `<dialog>` with an
      accessible name and description, focuses Queen in a modal focus cycle,
      keeps Tab/Shift+Tab inside its Q/R/B/N and Cancel buttons, cancels with
      Escape or Cancel without playing the move, restores focus to the
      destination square and completes the move with the chosen piece while
      returning focus to the board.
- [ ] **Check/mate/stalemate:** check shows an in-check status and king
      highlight; checkmate/stalemate end the game, disable board moves and show
      the appropriate result (use a known short mate such as `1. f3 e5 2. g4
      Qh4#`); the checkmated king is also highlighted and labelled in check.
- [ ] **Draw rules:** threefold repetition and 50-move positions offer claim
      buttons at the live position; claiming ends the game with the reason;
      fivefold repetition, insufficient material and the 75-move rule end the
      game automatically; checkmate on the 75th-move boundary is a win. Claims
      by intended move are not offered (documented limitation).
- [ ] **History/review:** move rows show SAN; first/previous/next/latest and
      row clicks browse snapshots; review banner appears; squares remain
      keyboard-focusable with read-only labels but cannot be activated or
      changed; the active board square is preserved across review navigation;
      live state is preserved on Return to live; FEN shows the displayed
      position.
- [ ] **Takeback/new game:** both actions require confirmation; Cancel/Escape
      does nothing; confirming takeback truncates history, restores the prior
      position/status, clears a claimed draw and adds `Unrated practice`;
      confirming new game resets board, history, badge and FEN.
- [ ] **About & licenses:** About & licenses opens a native modal with GPL and
      third-party information; local links resolve in `dist/`; the canonical
      `LICENSE` and `THIRD_PARTY_NOTICES.md` are embedded and readable; Escape
      and Close dismiss it.
- [ ] **Runtime locality:** all requests are to the serving origin; no remote
      URLs appear in `src/` or `styles/`; `shakmaty` is not a dependency of the
      root app package.
- [ ] **Desktop layout (for example 1440 px wide):** primary navigation is
      visible in the header, mobile bottom nav is hidden, the analysis side
      column sits to the right of the board, and there is no horizontal
      overflow.
- [ ] **Tablet layout (for example 820 px wide):** primary nav is hidden,
      mobile bottom nav is visible, the side column moves below the board stage
      with its panels in two columns and full-width FEN, and there is no
      horizontal overflow.
- [ ] **Mobile layout (for example 390 px wide, 320 px minimum):** single
      column, side panel below the board, no horizontal overflow. At the bottom
      of the page the footer text clears the fixed mobile navigation.
- [ ] **Accessibility smoke check:** keyboard Tab reveals the skip link and
      focus rings; board uses role grid/row/gridcell with a single Tab stop,
      roving `tabindex`, arrow-key focus navigation and Enter/Space activation;
      buttons have labels and disabled states; native dialogs (About,
      confirmations and promotion) receive and contain focus and dismiss with
      Escape, with promotion returning focus to the destination square;
      status/review/claim messages use live regions; icons are hidden from
      assistive technology.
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
- The FEN panel is a read-only `<textarea>` so long positions wrap within the
  panel; it is not an editable position loader. FEN setup is only available in
  native tests through `Game::from_fen`/`Position::from_fen`, not in the UI.
- Headless real-browser automation is useful for scenario checks, but the
  project does not yet commit a browser test harness to the repository.

## Adding Tests in Later Milestones

- Pure rules/history logic (rules, move generation, history snapshots, draw
  evaluation) belongs in `caw-and-check-core` and must have native
  unit/integration tests.
- Engine protocol types belong in `caw-and-check-engine-protocol` with JSON
  round-trip/validation tests; search/evaluation/profile logic belongs in
  `caw-and-check-engine` with native unit/integration tests and must keep core
  as the only rules source.
- Controller/browser-independent UI state belongs in `src/play.rs` unit tests.
- UI/browser behaviour should add automated tests where practical; until then,
  every UI change must document manual verification at desktop, tablet and
  mobile widths in its pull request. The planned browser-worker milestone will
  add dev-only Playwright tests covering Chrome, Edge, Firefox and Android
  Chrome, recording exact device/OS/browser/thermal/battery conditions for the
  Samsung Galaxy A52s 5G reference device.
- Every bug fix should add a regression test unless impossible; explain why in
  the pull request if not.
