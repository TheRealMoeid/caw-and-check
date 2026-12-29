# ADR-0006: Shakmaty for Rules, Position Equality and Draws

- **Status:** Accepted
- **Date:** 2026-12-29
- **Deciders:** Project owner
- **Milestone:** Rules & History

## Context

The foundation milestone had no chess rules. The Rules & History milestone
needs complete legal move generation for a two-sided local board and for draw
detection that depends on exact position history:

- legal moves including castling, en passant, promotions and king safety;
- check, checkmate and stalemate;
- FIDE repeated-position equality and hashing (including castling rights and
  legally available en passant captures, excluding move counters);
- insufficient material, the 50-move and 75-move rules, with checkmate taking
  precedence when the final move both mates and reaches the 75-move threshold;
- SAN and FEN for display and history.

A hand-written move generator and repetition tracker would be a large
correctness risk. The project license was already moved to GPL-3.0-or-later to
align with using [`shakmaty`](https://github.com/niklasf/shakmaty).

## Decision

1. Add `shakmaty 0.31.0` as a workspace dependency used **only** by
   `caw-and-check-core`. The root application crate must not depend on
   Shakmaty directly and consumes only core wrapper types.
2. Wrap Shakmaty's standard-chess state in core types:
   - `Square`, `Move` and `Position` in `crates/chess-core/src/position.rs`;
   - `Game`, `GameStatus`, `GameError`, `MoveRecord`, `DrawReason`,
     `DrawClaim` and `DrawClaimError` in `crates/chess-core/src/game.rs`.
   Shakmaty types never appear in the browser crate's API.
3. Use Shakmaty's built-in FIDE-aware `Eq`/`Hash` implementation for
   `Position`, forwarding equality and hashing to `shakmaty::Chess`. Repeat
   counts are tracked with `HashMap<Position, u32>` in `Game`. Position
   equality covers piece placement, side to move, castling rights and legally
   available en passant captures, and ignores halfmove/fullmove counters.
4. Display FEN with `EnPassantMode::Always` so the read-only FEN panel shows the
   en passant target after any double pawn push; repetition comparison retains
   Shakmaty's legal-en-passant behavior. The two representations serve
   different purposes and are intentionally separate.
5. Define draw behavior explicitly in `Game`:
   - **Automatic, after a move:** checkmate first; then stalemate; then
     Shakmaty's insufficient-material result; then fivefold repetition; then
     the 75-move rule (`halfmove_clock >= 150`). Automatic draws only apply
     when the position is otherwise ongoing, which enforces the FIDE
     checkmate-precedence rule.
   - **Claimable for the current position:** threefold repetition (position
     occurred at least three times) and the 50-move rule
     (`halfmove_clock >= 100`). The UI offers explicit claim buttons only at
     the live position; claiming ends the live game with the corresponding
     `DrawReason`.
   - **Out of scope and documented as a limitation:** claims made by declaring
     an intended move in advance (for example writing a move that would create
     a threefold repetition or reach 100 halfmoves), and submission of a move
     that would complete 75 moves. The UI also has no clock or time-control
     draws.
6. `insufficient_material` means the standard insufficient-material rule as
   detected by Shakmaty. It is **not** a complete dead-position detector; no
   claim is made to cover every position in which checkmate is impossible.
7. Takebacks decrement the stored repetition count for the removed snapshot
   and remove zeroed entries, so later repetition detection reflects only live
   history.

## Consequences

### Positive

- Legal-move generation, SAN/FEN and FIDE repetition equality come from a
  maintained, tested chess library rather than custom bitboard code.
- The app crate stays independent of Shakmaty, so the domain types can change
  internals without rewriting components.
- Draw precedence (checkmate over the 75-move rule) and repetition tracking are
  covered by focused native tests, including perft counts for standard
  positions.
- License compatibility is explicit: Shakmaty is GPL-3.0-or-later and is
  recorded in `THIRD_PARTY_NOTICES.md`.

### Negative and risks

- The lockfile grows by eleven packages (Shakmaty plus its transitive
  dependencies), increasing build time and binary size slightly.
- The wrapper adds a small conversion layer over Shakmaty types.
- Claimable draws cover only the current position; intended-move claims and
  complete dead-position detection remain unimplemented and are stated as
  limitations in the UI and docs.
- Updating Shakmaty later requires re-running rules, history and browser checks
  because move encoding, equality semantics or draw APIs could change.

## Alternatives Considered

- **Write a custom move generator, SAN/FEN formatter and repetition tracker:**
  rejected because subtle castling, en passant, promotion, king-safety and
  repetition rules are easy to get wrong, and extensive perft testing would
  still be required.
- **Use a minimal move-only crate and hand-roll draws/history:** rejected
  because repetition equality, draw precedence and SAN/FEN would remain
  project-owned correctness risks; Shakmaty already provides them and a test
  suite.
- **Expose Shakmaty types directly to Leptos components:** rejected because it
  would couple UI code to a third-party API, complicate future engine or
  variant changes, and blur the pure-core boundary.
- **Integrate a full chess engine now:** rejected as out of scope; bot strength,
  search and calibration belong to a later milestone.

## References

- [`../ARCHITECTURE.md`](../ARCHITECTURE.md)
- [`../TESTING.md`](../TESTING.md)
- [`../../THIRD_PARTY_NOTICES.md`](../../THIRD_PARTY_NOTICES.md)
- [`../../crates/chess-core/src/position.rs`](../../crates/chess-core/src/position.rs)
- [`../../crates/chess-core/src/game.rs`](../../crates/chess-core/src/game.rs)
- [`../../crates/chess-core/tests/rules.rs`](../../crates/chess-core/tests/rules.rs)
- [`../../crates/chess-core/tests/history.rs`](../../crates/chess-core/tests/history.rs)
