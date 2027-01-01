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

### Rules & History milestone — merged 2026-12-30

Merged from `feat/rules-history` into `feature/foundation` (PR #2, merge
commit `507bca9`). Delivered:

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
- Native tests (47 total at verification), strict Rustdoc/Clippy checks,
  debug/release Trunk builds, browser checks at desktop/tablet/mobile widths
  down to 320 px and documentation updates including ADR-0006 and ADR-0007.

### Engine Core milestone — merged 2026-12-31

Merged from `feat/engine-core` into `feature/foundation` (PR #3, merge commit
`2cb73465ef7c0c0b2243fd09aad3f3abed1b9818`). Delivered:

- `caw-and-check-core` engine-support APIs without changing rules semantics:
  fixed-capacity `MoveList` (`arrayvec`, max 271), `Position::legal_moves_list`,
  `Position::pieces`, Zobrist `Position::position_key` (legal en passant only),
  `Position::play_generated` and `Game::positions`.
- `caw-and-check-engine-protocol` v1: plain serializable `SearchRequest`,
  `SearchResponse`, `SearchResult`, diagnostics, stop reasons, scores, errors,
  validated `LevelId` (`1..=30`) separate from validated `ProfileId`, and
  request/generation/game/ply correlation for stale-result rejection.
- `caw-and-check-engine`: pure-Rust baseline using only core as its rules
  source — iterative-deepening alpha-beta/PVS, quiescence with check evasions,
  fixed 4 MiB transposition table budget with repetition-context-guarded score
  cutoffs, move ordering, classical tapered evaluation, optional claimable-draw
  handling inside search, automatic draw/checkmate precedence, limits/
  cancellation and a legal fallback move. The root never claims a draw or
  returns a claim action. Registry contains only the unnumbered
  `preview-baseline` profile.
- Native unit and integration tests, a native release benchmark, Wasm library
  compilation checks and ADR-0008. RustyNNUE remains research/reference only and
  is not integrated.
- Explicitly **not** in this milestone: 30-level ladder, profile calibration,
  coach/character work, browser worker, computer-opponent UI, books, tablebases,
  NNUE, threads or advanced pruning.

### Engine Browser Gates 1–2 — merged 2027-01-01

Merged from `feat/engine-browser` into `feature/foundation` through PR #4
(merge commit `9d67ff1cf2e30eeddb2efe93bf23cb102106df4f`). Delivered in these
gates:

- Separate `caw-and-check-engine-worker` package built by Trunk as a lazy
  dedicated module Web Worker (`engine_worker_loader.js`, `engine_worker.js`,
  `engine_worker_bg.wasm`) with a typed `Ready` handshake and structured
  error replies. The production worker does not execute engine search: it
  rejects `SearchRequest` with `unsupported_message`.
- Versioned `caw-and-check-engine-wire` transport envelope
  (`WIRE_VERSION = 1`) around protocol v1, a `wasm32` `serde-wasm-bindgen`
  codec that serializes large integer types as `BigInt` and passes messages by
  structured clone rather than JSON, and test-only `transport-probe` fixtures
  excluded from production bundles.
- App-side lazy worker service (`src/engine/worker.rs`) that creates at most
  one module Worker on demand and tracks ready/busy/failed/disposed states. The
  app depends on protocol/wire types but **not** on `caw-and-check-engine`,
  and the service is not yet connected to `PlayState` or any UI.
- Development-only Playwright browser verification harness under
  `tests/browser/` (locked `@playwright/test 1.66.1`, `npm ci`). Local Windows
  debug and release verification each passed 18 tests (6 tests × 3 projects)
  using Playwright-managed Chromium, Playwright-managed Firefox and installed
  Microsoft Edge 159.0.4402.78. Installed Google Chrome was unavailable and was
  not tested; the Samsung Galaxy A52s 5G has not been tested for this
  milestone. No low-end or physical Android performance claim is made. The
  GitHub Actions CI workflow is configured to use only the two managed browser
  projects, as documented in [`TESTING.md`](TESTING.md).
- Native, Clippy, strict Rustdoc, Wasm, Trunk and browser-harness checks passed
  as recorded in [`TESTING.md`](TESTING.md).

Still **unimplemented** in the Engine Browser milestone: the engine search
handler in the worker, `ComputerSession`, preview computer mode (human White,
computer Black, unnumbered, no rating or ladder position), PlayState/UI
integration, pair-takeback integration and physical Android performance tests.
Worker-only execution remains the design contract: no main-thread fallback, no
COOP/COEP or SharedArrayBuffer requirement, termination for cancellation, stale
result rejection via correlation fields, and fixed memory bounds. Local practice
remains the default mode. The full Engine Browser milestone is **not complete**.

Lessons, persistence and accounts remain future milestones.

## Current

No feature milestone is currently active. The remaining Engine Browser work
listed above requires separate approval before implementation; CI
infrastructure changes do not complete that milestone.

## Planned

The following sequence is tentative and requires explicit approval before each
milestone starts. None of these features exists in the codebase today.

### 1. 30-level difficulty ladder and calibration

- Implement 30 distinct difficulty profiles mapped to `LevelId 1..=30`;
  Level 30 carries the long-term ambition of a genuine Grandmaster-level
  challenge.
- Design human-like behavioral difficulty profiles and calibrate beyond
  bot-vs-bot play as defined in the approved calibration approach.
- Treat any Caw rating as an internal calibration hypothesis only; never display
  it as a verified rating or FIDE rating.
- Keep engine strength independent from coach character identity.
- Add perft/regression, strength-tier and performance tests; keep the kernel
  boundary replaceable behind the protocol.

*Depends on the completed Engine Core milestone and completion of the Engine
Browser milestone.*

### 2. Coach domain and dialogue system

- Introduce typed coach events and already-classified chess facts.
- Build dialogue selection and Rook's voice for reactions/lessons; one crow coach
  initially, with character identity independent of engine profiles/strength.
- The coach never chooses legal moves or changes evaluations.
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

- Performance and bundle-size review, broader browser verification (including
  physical Android performance tests and the Samsung Galaxy A52s 5G with exact
  device conditions recorded) and accessibility audit.
- Expand the existing development-only Playwright browser harness beyond worker
  packaging/transport to broader UI scenarios.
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
