# ADR-0005: Separate Live State From Review History and Bot Strength From Coach Identity

- **Status:** Accepted. The live-state/review-history separation is implemented
  in the Rules & History milestone; the bot-strength/coach-identity separation
  remains a design contract for later milestones.
- **Date:** 2026-12-22 (status updated 2026-12-29)
- **Deciders:** Project owner

## Context

Two future product requirements are easy to entangle in early code:

1. Players will play games, take back moves and review games afterwards. If
   review navigation mutates the same state that drives live play, rewinding
   can accidentally change the active position, clocks or result.
2. The product plans an opponent ladder from 100 to 1500 and one original crow
   coach, **Rook**, for v1, with later expansion to more characters. If bot
   strength is tied to a character's name/art/voice, adding or swapping
   characters risks changing chess behavior.

The Rules & History milestone now implements the live-state/review-history side
of this decision in `caw-and-check-core` (`Game`, `ReviewCursor`) and the
`PlayState` controller. No engine, bot profiles, dialogue or progression code
exists yet; the coach dock remains static copy, and Learn/Review navigation
items remain disabled. The bot-strength/coach-identity side therefore remains a
contract for later milestones.

## Decision

### Live state vs review history (implemented)

- **Live game state is the single authority** for legal moves, side to move,
  clocks (future) and results.
- A **separate review cursor/snapshot list** drives what the board displays
  while reviewing; browsing snapshots never mutates the live position.
- Taking back a move in an active game truncates live history; taking back in
  a rated game marks that game as **unrated practice**.
- Post-game review is read-only.

### Bot strength vs coach character (design contract, not implemented)

Separate three layers:

```text
difficulty tier (100..1500 Elo) ──► BotId / SkillProfile        (chess strength)
roster mapping                  ──► CharacterId / CoachProfile  (voice, art, moods)
coach events + engine facts     ──► dialogue selection          (what is said)
```

- The engine knows a tier's search/decision profile, never the coach's name.
- The coach receives typed, already-classified events and facts; it never
  selects legal moves or alters an evaluation.
- For v1, all fifteen planned tiers map to Rook. A later roster mapping can
  assign other characters to tiers without changing engine code.

## Consequences

### Positive

- Review and live play cannot accidentally share mutable state. In the current
  code, history browsing only moves a separate `ReviewCursor`; `Game::take_back`
  is the sole live-history truncation path and marks the game as unrated
  practice.
- Engine changes and character/dialogue changes can proceed independently.
- Ratings/calibration remain comparable across characters.
- The disabled Learn/Review navigation items and static coach dock keep future
  concepts visible without pretending they exist.

### Negative and risks

- Implementations must maintain explicit snapshot conversion/copying when
  applying moves; naive references to a single mutable board are disallowed.
- More types/structures are needed than a quick prototype would use.
- The live/review separation is now enforced by core and `PlayState` tests; the
  bot/coach separation remains an unenforced design contract until engine and
  coach milestones add code and tests.

## Alternatives Considered

- **Single mutable game object with an undo stack driving both play and
  review:** rejected because navigating review can then alter live state or
  clocks, and rated takebacks become error-prone.
- **Tying difficulty directly to coach identity:** rejected; it blocks using
  different characters at the same tier and risks changing calibrated playing
  strength when voice/art changes.
- **Letting the coach/LLM choose moves or adjust evaluation:** rejected; chess
  legality and strength belong to the rules/engine layers.

## References

- [`../ARCHITECTURE.md`](../ARCHITECTURE.md) — "Contracts for Future Milestones"
- [`../ROADMAP.md`](../ROADMAP.md) — milestone status and planned engine/coach milestones
