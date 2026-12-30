# ADR-0007: Authoritative Live Game, Read-Only Review Cursor and Explicit Takeback

- **Status:** Accepted
- **Date:** 2026-12-29
- **Updated:** 2026-12-30 (roving-tabindex board and focus-managed promotion modal)
- **Deciders:** Project owner
- **Milestone:** Rules & History
- **Related:** [ADR-0005](0005-live-state-and-coach-decoupling.md)

## Context

ADR-0005 set the design contract: live game state must be authoritative and
review navigation must not mutate it. The Rules & History milestone is the
first implementation of that separation. It must support:

- real move history and SAN display;
- browsing any earlier ply without changing the live game;
- promotions requiring an explicit piece choice;
- takebacks that truncate live history and mark the game as unrated practice;
- a clean new-game reset;
- honest local-only scope without bots, clocks, lessons or persistence.

## Decision

### Core model

- `Game` in `crates/chess-core/src/game.rs` owns the initial position, the
  authoritative live position, the live status, the `unrated_practice` flag,
  repetition counts and an ordered `Vec<MoveRecord>`. Each `MoveRecord` stores
  the move, SAN, side, an owned immutable `Position` snapshot after the move,
  and the status immediately after that move.
- `ReviewCursor` in `crates/chess-core/src/review.rs` is a separate small value
  containing a ply. It clamps to `0..=game.ply_count()` and only reads
  `Game` snapshots and status. It cannot mutate a `Game`.
- `Game::take_back()` is the only API that removes live history. It pops the
  last record, decrements repetition counts, restores the previous snapshot and
  status (or the initial position when empty), clears any claimed draw and sets
  `unrated_practice = true`. It works from checkmate or a claimed draw as well
  as an ongoing game.

### Browser controller

- `PlayState` in `src/play.rs` holds separate reactive signals for the live
  `Game`, the `ReviewCursor`, selected square, active board square, pending
  promotion, pending confirmation dialog and About dialog. It is the single
  shared context for the board, player strips, game controls, side panel, top
  bar and dialogs.
- `displayed_*` accessors read `game` + `cursor`; live mutations operate on
  `game` and then move the cursor to the live ply. Navigation (`go_to_ply`,
  `go_to_first`, `go_to_previous`, `go_to_next`, `return_to_live`) only changes
  the cursor and clears transient selection/promotion state while preserving
  the active board square.
- The board uses a roving `tabindex`: `PlayState` tracks one active square
  (initially and after a new-game reset `a8`, the first square in DOM/reading
  order) that has `tabindex="0"`, while the other 63 squares have
  `tabindex="-1"`. Arrow keys move focus and update the active square; focusing
  or clicking a square also updates it. Successful moves set the active square
  to `move.to()`, review navigation/takeback preserve it, and promotion
  cancellation restores it to the destination. Enter and Space use native
  button activation; Tab exits the board normally and Shift+Tab returns to the
  active square. The checked king square is highlighted for both ongoing check
  and checkmate.
- The board is interactive only when the cursor is at the live ply, the live
  game is not over, and no promotion is pending. In review, squares remain
  focusable for reading with arrow keys, but activation is ignored and ARIA
  labels announce `read-only review`.
- A pawn reaching the last rank opens a native `<dialog>` promotion modal with
  queen, rook, bishop and knight choices plus Cancel; Sahne SVGs are reused
  through `Piece::asset_path`. The dialog has an accessible name and
  description, moves focus to Queen on open, and contains Tab/Shift+Tab within
  its choices. Escape or Cancel clears the pending promotion/selection without
  playing the move and restores focus to the destination board square; choosing
  a piece completes the move and returns focus to the destination. The board is
  non-interactive while the modal is open.
- The move list groups live records into numbered White/Black rows. Selecting a
  row or the first/previous/next/latest controls moves only the review cursor.
  The FEN panel is a read-only `<textarea>` showing the displayed position and
  updates with the cursor.
- Takeback and new game open native `<dialog>` confirmations. Cancel or Escape
  dismisses them without changing state; confirming performs the core action.
  New game replaces `Game` with a fresh game, resets the cursor and active board
  square to `a8`, and clears unrated-practice status.
- About & licenses uses a native `<dialog>` with canonical `LICENSE` and
  `THIRD_PARTY_NOTICES.md` embedded with `include_str!` and copied into `dist/`
  by Trunk. The same files are linked as local files from the dialog.

### Scope

- Both sides are controlled locally by the same person. There is no bot,
  engine, clock, draw offer, resignation, lesson, coach dialogue, XP/streak or
  rating logic.
- There is no browser persistence; reloading starts a fresh local game.
- `unrated_practice` is currently a local flag and badge; no rated mode exists
  yet, so the flag records the intended contract for future rated play.

## Consequences

### Positive

- Reviewing cannot corrupt live moves, repetition counts, status or unrated
  state; core and `PlayState` tests enforce this.
- Roving tabindex, a focus-managed promotion modal and preserved active-square
  state keep keyboard and screen-reader users from tabbing through 64 squares
  and make cancellation/focus restoration deterministic.
- Snapshots make every historical view exact, including SAN, side to move,
  castling/en passant state and recorded status.
- Explicit confirmations make destructive actions hard to trigger accidentally
  by mouse or keyboard, and takebacks are transparently marked unrated.
- All game interaction stays in the browser with no network or storage
  dependencies.

### Negative and risks

- Every move stores a full cloned position snapshot. Memory grows linearly with
  game length; this is negligible for a single local game but would need review
  before storing many games or adding persistence.
- There is no redo branch: takeback permanently truncates live history and
  clears claimed draws, which is why confirmation is required.
- The displayed FEN and review status reflect the recorded state at the time
  of each move. A claimed draw is shown only at the live ply; earlier snapshots
  keep their immediately-recorded status, matching the documented
  `Game::status_at` behavior.
- No persistence means refreshing loses the game and its unrated flag.

## Alternatives Considered

- **Single mutable board with an undo stack for both play and review:**
  rejected by ADR-0005; navigating history could alter live state or future
  repetition counts.
- **Recompute positions by replaying moves on every cursor change:** rejected
  in favor of immutable snapshots for simpler correctness and exact status/FEN
  display; the memory cost is acceptable for local play.
- **Immediate takeback without confirmation:** rejected because truncation is
  irreversible and silently converts the game to unrated practice.
- **Keep review navigation inside `Game`:** rejected to keep the core live
  model free of UI cursor concerns and to make read-only review structural.
- **Store games in `localStorage` now:** rejected as out of scope for this
  milestone; persistence and rating need a separate design.

## References

- [`../ARCHITECTURE.md`](../ARCHITECTURE.md)
- [`../TESTING.md`](../TESTING.md)
- [`0005-live-state-and-coach-decoupling.md`](0005-live-state-and-coach-decoupling.md)
- [`../../crates/chess-core/src/game.rs`](../../crates/chess-core/src/game.rs)
- [`../../crates/chess-core/src/review.rs`](../../crates/chess-core/src/review.rs)
- [`../../src/play.rs`](../../src/play.rs)
- [`../../src/board.rs`](../../src/board.rs)
