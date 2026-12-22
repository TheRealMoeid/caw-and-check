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

**No implementation milestone is in progress.** The repository is paused at the
completed foundation milestone while the documentation and public repository
checkpoint is reviewed.

## Planned

The following sequence is tentative and requires explicit approval before each
milestone starts. None of these features exists in the codebase today.

### 1. Rules and history foundation

Goal: establish correct chess rules and a clean split between live play and
review.

- Add `shakmaty` for legal move generation, check/checkmate/stalemate and draw
  rules.
- Replace the static board preview with an interactive, accessible board:
  piece selection, legal-move highlighting, castling, en passant and a
  promotion picker.
- Model live game state separately from undo/review snapshots.
- Implement the move list, navigation controls (first/previous/next/last) and
  read-only review browsing.
- Define rated takeback behavior: truncating live history marks the game as
  unrated practice.
- Add unit/integration tests for move legality, state transitions and review
  navigation; update all affected docs and add ADRs as decisions arise.

Out of scope for this milestone: bot search, calibration, lessons, dialogue and
progression.

### 2. Custom bot engine and calibrated opponent ladder

- Implement a custom engine and `SkillProfile`/`BotId` tiers from 100 to 1500.
- Design human-like behavioral difficulty profiles; calibrate beyond
  bot-vs-bot play as defined in the approved calibration approach.
- Keep engine strength independent from coach character identity.
- Add perft/regression, strength-tier and performance tests.

*Depends on the rules/history foundation.*

### 3. Coach domain and dialogue system

- Introduce typed coach events and already-classified chess facts.
- Build dialogue selection and Rook's voice for reactions/lessons; the coach
  never chooses legal moves or changes evaluations.
- Keep coach identity separate from engine tier; all initial tiers map to Rook.
- Support later roster mapping for additional characters without engine
  changes.

*Depends on the rules/history foundation; integrates with engine events.*

### 4. Lessons, practice and progression

- Interactive bite-sized lessons and adaptive practice.
- Player progress, XP, streak and rating behavior with optional browser-local
  persistence.
- Calibrated lesson difficulty and accessible feedback.
- Clear separation between rated play and unrated practice/takebacks.

*Depends on rules/history, engine and coach milestones.*

### 5. Release hardening (candidate)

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
