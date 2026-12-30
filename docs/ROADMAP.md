# Roadmap

This roadmap tracks real milestone status. Items move out of **Planned** only
when implementation begins, and out of **Current** only when the work is
implemented, verified, documented and committed. See
[`../CHANGELOG.md`](../CHANGELOG.md) for completed changes.

Status legend:

- **Completed** — implemented, verified and documented in the repository.
- **Current** — actively being worked on or awaiting review in this checkpoint.
- **Planned** — desired later work; not started and not a commitment until
  authorized.
- **Blocked** — cannot proceed without resolving a dependency or decision.

## Completed

### Foundation milestone — `0.1.0` (2026-12-23)

Delivered the responsive visual foundation and its documentation:

- Cargo workspace with `caw-and-check` (Leptos CSR/WASM) and pure
  `caw-and-check-core`.
- Trunk build/serve configuration and `.gitignore`.
- Static play-screen shell with header, desktop/mobile navigation, player
  strips, preview board, coach dock, analysis side panel, move-history
  placeholder, replay preview and footer.
- Vendored Sahne chess-piece SVGs with MIT-0 license and provenance notes.
- Supplied `Untitled.png` (517 × 609) shown uncropped in the side panel.
- Original Rook crow SVGs, favicon and self-hosted Fredoka/Nunito fonts with
  OFL texts.
- Native tests, formatting, lint, Rustdoc and browser verification at desktop,
  tablet and mobile widths.
- Complete foundation documentation set, ADRs and public GitHub repository.

## Current

### Rules & History milestone (`feat/rules-history`, pending review)

Implemented, verified and documented on `feat/rules-history`, targeting
`feature/foundation`; not yet merged. Delivered:

- `shakmaty 0.31.0` in `caw-and-check-core` for legal moves, captures,
  castling, en passant, Q/R/B/N promotions, check/checkmate/stalemate, SAN and
  FEN. The app crate consumes core wrapper types only.
- Interactive accessible board with legal-move highlighting, single-Tab-stop
  roving `tabindex`, arrow-key focus/active-square movement, Enter/Space
  activation, focus-managed native `<dialog>` promotion choices and read-only
  historical views; the checked king is highlighted in check and checkmate.
- Live game history with immutable snapshot per ply, SAN move list, FEN panel,
  clickable rows and first/previous/next/latest review navigation.
- Draw handling: automatic stalemate, insufficient material, fivefold
  repetition and 75-move rule; claimable threefold repetition and 50-move rule
  for the current position; checkmate precedence over the 75-move rule.
  Intended-move draw claims and complete dead-position detection remain out of
  scope and are documented as limitations.
- Explicit takeback/new-game confirmations; takeback truncates live history,
  clears a claimed draw and marks the game unrated practice.
- About & licenses native dialog with embedded/copied canonical `LICENSE` and
  `THIRD_PARTY_NOTICES.md`.
- Native tests (47 total at verification, including board roving-tabindex/
  arrow-key helpers, active-focus tracking, promotion cancellation focus
  restoration and check/checkmate king highlighting), strict Rustdoc/Clippy
  checks, debug/release Trunk builds, browser checks at desktop/tablet/mobile
  widths down to 320 px and documentation updates including ADR-0006 and
  ADR-0007.

Out of scope for this milestone: bot search, calibration, clocks, lessons,
dialogue, progression, persistence and accounts.

## Planned

The following sequence is tentative and requires explicit approval before each
milestone starts. None of these features exists in the codebase today.

### 1. Custom bot engine and calibrated opponent ladder

- Implement a custom engine and `SkillProfile`/`BotId` tiers from 100 to 1500.
- Design human-like behavioral difficulty profiles; calibrate beyond
  bot-vs-bot play as defined in the approved calibration approach.
- Keep engine strength independent from coach character identity.
- Add perft/regression, strength-tier and performance tests.

*Depends on the completed rules/history foundation.*

### 2. Coach domain and dialogue system

- Introduce typed coach events and already-classified chess facts.
- Build dialogue selection and Rook's voice for reactions/lessons; the coach
  never chooses legal moves or changes evaluations.
- Keep coach identity separate from engine tier; all initial tiers map to Rook.
- Support later roster mapping for additional characters without engine
  changes.

*Depends on the completed rules/history foundation; integrates with engine
events.*

### 3. Lessons, practice and progression

- Interactive bite-sized lessons and adaptive practice.
- Player progress, XP, streak and rating behavior with optional browser-local
  persistence.
- Calibrated lesson difficulty and accessible feedback.
- Clear separation between rated play and unrated practice/takebacks.

*Depends on rules/history, engine and coach milestones.*

### 4. Release hardening (candidate)

- Performance and bundle-size review, broader browser verification and
  accessibility audit.
- Automated browser test harness if it can be maintained cleanly.
- Public deployment instructions and versioned release packaging.

## Blocked

No milestone is currently blocked by an external blocker or open decision.

The planned milestones above are **sequenced** rather than blocked: each one
depends on the preceding milestone being authorized and completed. In addition,
the following remain explicitly out of scope for v1 unless re-approved:

- Backend services, accounts, cloud sync or online multiplayer.
- Analytics/telemetry or runtime third-party network calls.
- Copying third-party characters or artwork (for example Duolingo's Oscar).
- Using Unicode glyphs or custom-drawn pieces in place of the licensed SVG set.
