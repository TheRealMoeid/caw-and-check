# ADR-0005: Separate Live State From Review History and Bot Strength From Coach Identity

- **Status:** Accepted. The live-state/review-history separation is implemented
  in the Rules & History milestone; the engine profile model now keeps all
  character knowledge out of engine/protocol types (Engine Core milestone), while
  roster mapping and dialogue remain design contracts for later milestones.
- **Date:** 2026-12-22 (status updated 2026-12-30)
- **Deciders:** Project owner

## Context

Two future product requirements are easy to entangle in early code:

1. Players will play games, take back moves and review games afterwards. If
   review navigation mutates the same state that drives live play, rewinding
   can accidentally change the active position, clocks or result.
2. The product plans **30 distinct difficulty profiles** and one original crow
   coach, **Rook**, for v1, with later expansion to more characters. Level 30 is
   the long-term ambition for a genuine Grandmaster-level challenge, not a
   claim that the current baseline engine already reaches it. If bot strength is
   tied to a character's name/art/voice, adding or swapping characters risks
   changing chess behavior. Any Caw rating attached to a difficulty hypothesis
   is an internal calibration estimate only; it is never shown as a verified
   rating or as a FIDE rating.

The Rules & History milestone implements the live-state/review-history side of
this decision in `caw-and-check-core` (`Game`, `ReviewCursor`) and the
`PlayState` controller. The Engine Core milestone adds a pure-Rust protocol and
engine with a profile registry that separates numeric level, profile id and
search configuration, and contains no character id, name, voice, art or
dialogue. No numbered 30-level ladder, coach dialogue or progression exists
yet; the coach dock remains static copy, and Learn/Review navigation items
remain disabled. Roster mapping and dialogue therefore remain contracts for
later milestones.

## Decision

### Live state vs review history (implemented)

- **Live game state is the single authority** for legal moves, side to move,
  clocks (future) and results.
- A **separate review cursor/snapshot list** drives what the board displays
  while reviewing; browsing snapshots never mutates the live position.
- Taking back a move in an active game truncates live history; taking back in
  a rated game marks that game as **unrated practice**.
- Post-game review is read-only.

### Bot strength vs coach character (engine floor implemented; roster/dialogue future)

Separate three layers:

```text
difficulty level (LevelId 1..=30) ──► ProfileId / Profile        (chess strength)
roster mapping                    ──► CharacterId / CoachProfile  (voice, art, moods)
coach events + engine facts       ──► dialogue selection          (what is said)
```

- The engine knows a profile's search/decision configuration, never the coach's
  name or any character data. `LevelId` is a validated `1..=30` product label
  separate from `ProfileId`.
- The coach receives typed, already-classified events and facts; it never
  selects legal moves or alters an evaluation.
- For v1, one coach, Rook, is planned initially, and all 30 levels are intended
  to map to Rook. Character identity stays independent of engine profiles and
  strength; a later roster mapping can assign other characters without changing
  engine code.
- Internal strength hypotheses, including any Caw rating, are calibration
  notes only and must never be presented as verified ratings or FIDE ratings.

## Consequences

### Positive

- Review and live play cannot accidentally share mutable state. In the current
  code, history browsing only moves a separate `ReviewCursor`; `Game::take_back`
  is the sole live-history truncation path and marks the game as unrated
  practice.
- Engine changes and character/dialogue changes can proceed independently; the
  protocol and profile types are already free of character fields.
- Ratings/calibration remain comparable across characters and are explicitly
  hypotheses until measured and reviewed.
- The disabled Learn/Review navigation items and static coach dock keep future
  concepts visible without pretending they exist.

### Negative and risks

- Implementations must maintain explicit snapshot conversion/copying when
  applying moves; naive references to a single mutable board are disallowed.
- More types/structures are needed than a quick prototype would use.
- The live/review separation is enforced by core and `PlayState` tests; the
  engine/profile boundary is enforced by protocol/engine tests and the crate
  dependency graph. Roster mapping and coach dialogue remain unenforced design
  contracts until those milestones add code and tests.

## Alternatives Considered

- **Single mutable game object with an undo stack driving both play and
  review:** rejected because navigating review can then alter live state or
  clocks, and rated takebacks become error-prone.
- **Tying difficulty directly to coach identity:** rejected; it blocks using
  different characters at the same level and risks changing calibrated playing
  strength when voice/art changes.
- **Letting the coach/LLM choose moves or adjust evaluation:** rejected; chess
  legality and strength belong to the rules/engine layers.
- **Treating the 30 levels as a 15-tier ladder or exposing a 100–1500 rating
  scale:** rejected; the earlier 15-level/100–1500 plan is superseded by the
  30-profile product direction, and internal Caw ratings are not verified
  ratings.

## References

- [`../ARCHITECTURE.md`](../ARCHITECTURE.md) — architecture and future contracts
- [`../ROADMAP.md`](../ROADMAP.md) — milestone status and planned engine/coach milestones
- [`0008-engine-core-protocol-and-profile-boundaries.md`](0008-engine-core-protocol-and-profile-boundaries.md) — protocol, engine and profile boundaries
