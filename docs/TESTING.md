# Testing and Verification

This document explains how Caw & Check is tested today, the exact commands to
reproduce those checks, and what is not yet covered. Update it whenever tests
or verification procedures change.

## Test Categories

| Category | What it checks | Where |
| --- | --- | --- |
| Core unit tests (6) | Piece-set path mapping is unique for all 12 pieces, paths are local `.svg` paths, display names are readable; algebraic square parsing/rejection; position equality ignores move counters and distinguishes legally capturable en passant rights | `crates/chess-core/src/pieces.rs`, `crates/chess-core/src/position.rs` |
| Core rules integration tests (12) | Standard perft counts; kingside/queenside castling and all castling legality/rights cases; en passant capture, expiry and pinned en passant; promotion choices and capture notation; check/checkmate/stalemate; insufficient-material cases; SAN disambiguation/captures; FEN round-trip and en passant notation | `crates/chess-core/tests/rules.rs` |
| Core history/draw integration tests (13) | FIDE repetition equality/hashing for counters/en passant/castling; SAN/snapshot records; clamped read-only review cursor; takeback truncation and unrated flag; takeback from checkmate; stale move rejection; threefold claim and count restoration after takeback; fivefold automatic draw; 50-move claim and 75-move automatic draw; checkmate precedence over 75-move draw; insufficient-material FEN start; rejected claims; promotion history | `crates/chess-core/tests/history.rs` |
| App controller unit tests (5) | Selection/legal targets and live move updates; review navigation read-only isolation; explicit promotion choice; takeback confirmation/unrated marking; status text for ongoing/checkmate/draw | `src/play.rs` |
| Asset/license integration tests (6) | All 12 Sahne SVGs exist with original `viewBox="0 0 100 100"` and no remote references; MIT-0 license is preserved; `Untitled.png` is a real PNG with 517 × 609 dimensions; shell/license assets exist and are non-empty; `LICENSE` and `THIRD_PARTY_NOTICES.md` are copied by Trunk and embedded in the About dialog; runtime sources (`src/`, `styles/`) contain no `http://` or `https://` URLs | `tests/foundation_assets.rs` |
| Format check | Rust code matches `rustfmt` | `cargo fmt --all -- --check` |
| Lint check | Workspace has no warnings under Clippy across all targets | `cargo clippy --workspace --all-targets -- -D warnings` |
| Documentation build | Public Rust API docs build without dependency docs and with warnings denied (including missing docs) | `$env:RUSTDOCFLAGS = "-D warnings"; cargo doc --workspace --no-deps` |
| Browser bundle builds | Trunk compiles the Wasm app and produces a loadable static bundle in debug and release modes, including copied `LICENSE` and `THIRD_PARTY_NOTICES.md` | `trunk build`, `trunk build --release` |
| Manual/scripted browser verification | Layout, asset loading, fonts, responsive behaviour, interactive play/review/draw/takeback/dialog states, accessibility labels and console/network health in a real browser | Checklist below |

There are still no engine, bot, lesson, persistence or committed automated
browser tests because those features/harnesses do not exist yet. Pure chess
logic additions belong in native tests in `caw-and-check-core`; controller
logic belongs in `src/play.rs` tests; UI interactions should add automated tests
where practical.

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
trunk build
trunk build --release
```

`RUSTDOCFLAGS` persists for the rest of the PowerShell session; start a fresh
shell if you need to clear it.

Optional focused commands:

```powershell
# Only the pure domain crate tests (unit + rules + history)
cargo test -p caw-and-check-core

# Only the app controller tests
cargo test -p caw-and-check --lib

# Only the vendored-asset/license integration tests
cargo test -p caw-and-check --test foundation_assets

# Open generated Rust API docs after building them
cargo doc --workspace --no-deps --open
```

`trunk build --release` optimizes the Wasm bundle and writes the deployable
site to `dist/`. Neither `target/` nor `dist/` is committed.

## Current Results (Rules & History Milestone)

Recorded on 2026-12-29 on Windows with Rust 1.100.1, Cargo 1.100.1 and Trunk
0.22.3:

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | Passed with no diff |
| `cargo test --workspace` | **42 passed, 0 failed** — 5 app `PlayState` unit tests, 6 asset/license integration tests, 6 core unit tests, 12 rules integration tests, 13 history/draw integration tests, 0 doc tests |
| `cargo clippy --workspace --all-targets -- -D warnings` | Passed, no warnings |
| `$env:RUSTDOCFLAGS = "-D warnings"; cargo doc --workspace --no-deps` | Passed, no warnings |
| `trunk build` | Succeeded; wrote debug bundle to `dist/` with copied `LICENSE` and `THIRD_PARTY_NOTICES.md` |
| `trunk build --release` | Succeeded; wrote release bundle to `dist/` |

Browser verification was run against a local static server serving `dist/` in
a Playwright-controlled Chromium browser at four viewports: desktop
**1440 × 1100**, tablet **820 × 1100**, mobile **390 × 844** and minimum-width
**320 × 844**. All interactive scenarios below passed and the 320 px full-page
capture measured exactly 320 px wide (no horizontal overflow). The only console
warning was Trunk's benign `integrity` preload notice described below.

### Verified interactive scenarios

- **Initial board:** 64 `gridcell` buttons in 8 rows, 32 pieces with correct
  accessible names (Black at top, White at bottom), read-only FEN matching the
  standard starting position, `0 moves`, no claim bar, New game and Take back
  disabled on a fresh board.
- **Move by click:** selecting e2 highlights e4 (and e3) as legal targets;
  moving to e4 updates the board, adds `1. e4` to the move list, updates FEN to
  `rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1`, and shows
  `Black to move`.
- **Move by keyboard:** Tab/click focuses a square; Arrow keys move focus
  between squares; Enter selects e2 (label includes `selected`), ArrowUp twice
  focuses e4 (label includes `legal move`), Enter plays e4.
- **Promotion:** a pawn capture reaching a8 opens the Q/R/B/N picker (queen
  autofocused); Cancel closes the picker and leaves the pawn unmoved; repeating
  the move and choosing knight records `bxa8=N`, places a White knight on a8
  and disables the picker.
- **Review navigation:** clicking `Move 3, White: dxc6`, Next and Latest moves
  the board between historical snapshots and live; review banner and
  `Reviewing move N of 9 · read-only` status appear; historical squares show
  `read-only review` and ignore activation; attachment/live game is unchanged;
  Return to live restores interactivity.
- **Takeback:** opening Take back shows a native confirmation with the SAN of
  the last move; Cancel or Escape leaves the game unchanged; confirming removes
  the move, truncates history, adds the `Unrated practice` badge in the header,
  status and explanatory note, and restores the prior side to move.
- **Takeback after a claimed draw:** after a threefold draw claim, takeback
  removes the last move, clears `Game over`, restores an ongoing position (7
  moves, Black to move) and keeps the unrated-practice badge.
- **New local game:** confirmation explains the reset cannot be undone;
  confirming clears the board, move list, unrated badge and dialog, and returns
  to the starting FEN; the New game action disables again at a clean start.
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
  overflow and content clearing the fixed bottom nav.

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
- [ ] **Piece assets:** the network panel shows local files under
      `assets/pieces/sahne/` (`wb`, `wk`, `wn`, `wp`, `wq`, `wr`, `bb`, `bk`,
      `bn`, `bp`, `bq`, `br` as `.svg`); no piece image is broken. Player strip
      avatars reuse the knight SVG and the promotion picker reuses pieces.
- [ ] **Analysis image:** `assets/Untitled.png` loads at natural size
      517 × 609 and is rendered with matching aspect ratio; no cropping or
      fixed-height container distorts it.
- [ ] **Fonts:** Fredoka (brand, titles) and Nunito (body) load from
      `assets/fonts/` and no request goes to a third-party host.
- [ ] **Legal moves:** click and keyboard selection highlight legal targets;
      captures, castling, en passant and Q/R/B/N promotions apply correctly and
      update SAN, move list, FEN and status.
- [ ] **Check/mate/stalemate:** check shows an in-check status and king
      highlight; checkmate/stalemate end the game, disable board moves and show
      the appropriate result (use a known short mate such as `1. f3 e5 2. g4
      Qh4#`).
- [ ] **Draw rules:** threefold repetition and 50-move positions offer claim
      buttons at the live position; claiming ends the game with the reason;
      fivefold repetition, insufficient material and the 75-move rule end the
      game automatically; checkmate on the 75th-move boundary is a win. Claims
      by intended move are not offered (documented limitation).
- [ ] **History/review:** move rows show SAN; first/previous/next/latest and
      row clicks browse snapshots; review banner appears; squares remain
      keyboard-focusable with read-only labels but cannot be activated or
      changed; live state is preserved on Return to live; FEN shows the
      displayed position.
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
      focus rings; board uses role grid/row/gridcell with arrow-key focus
      navigation; buttons have labels and disabled states; native dialogs
      receive focus and dismiss with Escape; status/review/claim messages use
      live regions; icons are hidden from assistive technology.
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

- Pure logic (rules, move generation, history snapshots, draw evaluation,
  evaluation, calibration helpers) belongs in `caw-and-check-core` or future
  pure crates and must have native unit/integration tests.
- Controller/browser-independent UI state belongs in `src/play.rs` unit tests.
- UI/browser behaviour should add automated tests where practical; until then,
  every UI change must document manual verification at desktop, tablet and
  mobile widths in its pull request.
- Every bug fix should add a regression test unless impossible; explain why in
  the pull request if not.
