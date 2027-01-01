# Changelog

All notable changes to Caw & Check are recorded in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and the project aims to follow [Semantic Versioning](https://semver.org/).
Entries describe only work that is actually present in the repository; planned
work lives in [`docs/ROADMAP.md`](docs/ROADMAP.md).

## [Unreleased]

### Added

- Rules & History milestone: `shakmaty 0.31.0` in `caw-and-check-core` provides
  legal standard-chess moves, captures, castling, en passant, Q/R/B/N
  promotions, check/checkmate/stalemate, SAN and FEN. The app crate consumes
  only core types and never depends on Shakmaty directly.
- Accessible interactive board rendered as a labelled grid with a single-Tab-stop
  roving `tabindex`: arrow keys move focus and update the active square,
  Enter/Space activate the focused square, and active focus stays consistent
  across moves, review navigation, promotion handling and new-game resets.
  Squares expose selected/legal-target/capture/last-move/check states, with the
  checked king highlighted for both ongoing check and checkmate, and historical
  positions remain read-only. Pawn promotion uses a focus-managed native
  `<dialog>` with an accessible name and description, Q/R/B/N choices (reusing
  Sahne SVGs through `Piece::asset_path`), focus containment, Escape/Cancel
  cancellation without playing the move, and focus restoration to the board
  destination.
- Live game history with one immutable snapshot per ply, SAN move list,
  first/previous/next/latest navigation, clickable move-list entries and a
  read-only FEN panel. The review cursor is separate from live state.
- Draw handling: stalemate, Shakmaty's insufficient-material test, fivefold
  repetition and the 75-move rule end the game automatically; threefold
  repetition and the 50-move rule are claimable in the current position;
  checkmate takes precedence over the 75-move rule. Intended-move draw claims
  and complete dead-position detection remain out of scope.
- Explicit takeback and new-game confirmations. Takeback truncates live
  history, clears any claimed draw and marks the game `unrated_practice`; new
  game resets the board, history and flag.
- Accessible native `<dialog>` About & licenses, confirmation and promotion
  dialogs; the canonical `LICENSE` and `THIRD_PARTY_NOTICES.md` are embedded and
  copied to `dist/`.
- Native tests for rules (including perft positions), history, draws,
  takebacks, review, the `PlayState` controller, board roving-tabindex and
  arrow-key helpers, and license/asset integration; ADR-0006 and ADR-0007.
- Engine Core milestone: added the pure-Rust `caw-and-check-engine-protocol`
  crate (protocol v1) with plain serializable requests, responses, diagnostics,
  stop reasons, scores, errors and request/generation/game/ply correlation for
  stale-result rejection. `LevelId` is validated to `1..=30` and kept separate
  from `ProfileId`; no rules, search or character data live in the protocol.
- Engine Core milestone: added the pure-Rust `caw-and-check-engine` crate using
  `caw-and-check-core` as its only rules source. It implements
  iterative-deepening alpha-beta/PVS, quiescence with check evasions, a fixed
  default 4 MiB transposition table, move ordering, classical tapered
  evaluation, repetition/move-count draw awareness, deterministic depth/node/
  soft-time/hard-time limits, cancellation and a legal fallback move. Its
  registry contains only the unnumbered `preview-baseline` profile. The
  libraries compile for `wasm32-unknown-unknown`; native tests and a benchmark
  binary were added, and ADR-0008 records the boundaries and early benchmark
  evidence. RustyNNUE remains research/reference only and is not integrated.
- Engine Core milestone: added core engine-support APIs without changing rules
  semantics — fixed-capacity `MoveList` (`arrayvec`), allocation-light
  `Position::legal_moves_list`, `Position::pieces`, Zobrist
  `Position::position_key` (legal en passant only), `Position::play_generated`,
  `Position::is_insufficient_material` and `Game::positions`. At that
  historical milestone the browser app did not depend on the engine or protocol
  crates, and no browser worker, computer-opponent UI, numbered ladder or
  calibration existed. This entry describes Engine Core only; the later Engine
  Browser Gates 1–2 work changes the browser architecture and is recorded
  separately below.
- Engine Browser Gates 1–2 (merged into `feature/foundation` through PR #4,
  merge commit `9d67ff1cf2e30eeddb2efe93bf23cb102106df4f`): added a
  separate `caw-and-check-engine-worker` crate built by Trunk as a lazy
  dedicated module Web Worker, emitting the stable files
  `engine_worker_loader.js`, `engine_worker.js` and `engine_worker_bg.wasm`.
  The worker sends a typed `Ready` handshake and structured error replies. It
  does not execute engine search yet: the production worker rejects
  `SearchRequest` messages with `unsupported_message`.
- Engine Browser Gates 1–2: added the `caw-and-check-engine-wire` crate with a
  versioned envelope (`WIRE_VERSION = 1`) around unchanged protocol v1 payloads
  and a `wasm32` `serde-wasm-bindgen` codec that serializes large integer types
  as JavaScript `BigInt` and uses structured-clone transport rather than JSON.
  On `wasm32` the app now consumes protocol and wire types plus browser
  bindings, but it still does not depend on `caw-and-check-engine`; its
  app-side lazy worker service (`WorkerEngine`) is not connected to `PlayState`
  or the UI yet.
- Engine Browser Gates 1–2: added test-only `transport-probe` fixtures
  (excluded from production app and worker bundles) and a development-only
  Playwright verification harness under `tests/browser/` using locked
  `@playwright/test 1.66.1` (`npm ci`). Browser tests cover worker packaging,
  root deployment/MIME behavior, production probe exclusion and exact `u64`
  `BigInt` boundary transport; debug and release builds each passed 18 tests
  (6 tests × 3 projects) against Playwright-managed Chromium, Playwright-managed
  Firefox and installed Microsoft Edge 159.0.4402.78. Installed Google Chrome
  was unavailable and was not tested; the Samsung Galaxy A52s 5G and physical
  Android performance validation have not been tested for this milestone.
- Engine Browser Gates 1–2: recorded the accepted packaging, transport and
  cancellation direction in
  [`ADR-0009`](docs/decisions/0009-browser-worker-and-bigint-transport.md) and
  added a dated implementation-status update to
  [`ADR-0008`](docs/decisions/0008-engine-core-protocol-and-profile-boundaries.md).
  The full Engine Browser milestone is **not complete**: worker-side engine
  search execution, `ComputerSession`, preview computer mode, `PlayState`/UI
  integration, pair-takeback integration and physical Android performance tests
  remain unimplemented.
- Added the GitHub Actions CI workflow in `.github/workflows/ci.yml` for pull
  requests targeting `feature/foundation` and pushes to `feature/foundation`
  and `ci/github-actions`. The `rust-quality` and `wasm-browser` jobs run on
  `ubuntu-24.04` with read-only repository permissions and cover Rust
  formatting, workspace tests, native probe-feature compilation, Clippy, strict
  Rustdoc, five Wasm checks, four debug/release Trunk builds (including the
  test-only probe fixture) and Playwright with managed Chromium and Firefox
  against both artifact sets. Playwright failure traces are retained for seven
  days. The workflow adds no secrets, deployments, publishing, CodeQL, audits,
  coverage services or branch-protection changes, and does not replace manual
  browser or physical-device verification.

### Changed

- Relicensed original Caw & Check code, documentation and original artwork
  from MIT to the GNU General Public License, version 3 or later
  (GPL-3.0-or-later), aligning with the planned `shakmaty` dependency. The full
  GPL-3.0 text and project notice are now in `LICENSE`, and Cargo metadata
  declares `GPL-3.0-or-later`. Third-party components remain under their own
  licenses (including MIT-0 chess pieces and SIL OFL 1.1 fonts);
  `assets/Untitled.png` remains excluded from the project's license. At that
  relicensing checkpoint `shakmaty` was not yet a dependency and no Rules &
  History code had been added.
- Replaced the static `BoardPreview` and placeholder move/replay controls with
  the interactive board, real move history, review navigation, game status and
  local-practice actions. Player strips now show local play roles and turn
  state instead of preview stats; Learn and Review navigation remain disabled.
- `THIRD_PARTY_NOTICES.md` inventory regenerated from `cargo metadata`: 191
  third-party Rust packages (up from 180), adding Shakmaty and its 10 new
  transitive packages. The Engine Core milestone added no third-party packages
  (the count remains 191) and updated the direct-dependency table for
  `arrayvec`, `serde` and `serde_json` plus the new local workspace crates.
  Engine Browser Gates 1–2 added `serde-wasm-bindgen 0.6.5` to the Rust
  inventory (now 192 third-party packages), updated the direct browser
  dependency records, and recorded `@playwright/test 1.66.1` as
  development-only harness tooling.
- Documentation corrections for the current product direction: Rules & History
  is merged into `feature/foundation`; the plan is **30 distinct difficulty
  profiles** (not a 15-tier ladder or a 100–1500 displayed rating scale), with
  Level 30 as a long-term genuine Grandmaster-level challenge ambition. One
  crow coach, Rook, is planned initially, character identity stays independent
  of engine profiles/strength, and any Caw rating is an internal calibration
  hypothesis only — never shown as a verified rating or FIDE rating. README,
  Roadmap, Architecture, Project Structure, Testing and Contributing were
  synchronized with the implemented Engine Core milestone and remaining
  limitations.
- Corrected documentation that still described Engine Browser Gates 1–2 as
  awaiting review on `feat/engine-browser`; they are merged into
  `feature/foundation` through PR #4. Documented the CI workflow, its
  local-reproduction steps, managed Linux browsers and remaining manual or
  physical-device checks.

### Fixed

- Engine Core correctness revision: transposition-table score cutoffs now
  require a matching repetition-context fingerprint in addition to position
  key, halfmove clock, generation and depth. Cached `best_move` values remain
  available for ordering across contexts, root entries are cached with their
  context, and the old `draw_affected` cache suppression was removed. This
  prevents the same FEN reached through different move sequences from reusing
  history-dependent bounds. The TT now reports its actual rounded allocation
  (2,621,440 bytes from the 4 MiB budget).
- Claimable threefold-repetition and 50-move draws are now optional zero-score
  actions for the side to move inside search (a winning side may decline and
  play on; a losing side may claim). Fivefold repetition, the 75-move rule and
  insufficient material remain automatic draw scores unless checkmate takes
  precedence; the root still never claims or returns a draw-claim action.
- `SearchRequest::history_keys` validation now rejects histories whose length
  is not `ply + 1` with `InvalidHistoryKeys` (in addition to empty or
  mismatched final keys); protocol docs and synthetic fixtures were updated.
  `TerminalPosition` docs now include automatic draws that retain legal moves.
- Principal-variation extraction now tracks the current halfmove clock and
  repetition-context fingerprint, updating the context with the same
  reset/extend rules as search. TT entries with a matching context continue to
  be followed; a legal cached move from another history stops extraction
  instead of producing a misleading PV. Search-time cross-context move
  ordering is unchanged.
- `MoveList` conversion now panics loudly if the fixed-capacity array push ever
  fails instead of silently truncating legal moves.

## [0.1.0] - 2026-12-23

The initial, publicly released foundation milestone. This is a pre-release
visual shell: it does not contain chess rules, an engine, lessons, dialogue or
progression.

### Added

- Cargo workspace at the repository root with the `caw-and-check` Leptos
  application and the pure-Rust `caw-and-check-core` crate.
- Leptos 0.8.23 client-side/WASM shell built and served with Trunk 0.22.3:
  brand header, desktop primary navigation, mobile bottom navigation, player
  strips, static preview board, coach dock, analysis side panel, move-history
  placeholder and footer.
- Twelve chess-piece SVGs from Sahne Chess & Checkers Pieces (upstream commit
  `62468b3105af26a571fbb0119a5f8aca48966ace`), vendored with the unmodified
  MIT-0 `LICENSE` and provenance notes under `assets/pieces/sahne/`.
- Piece and piece-set abstractions (`Piece`, `PieceKind`, `Color`, `PieceSet`,
  `Piece::asset_path`) plus a static starting-position fixture in
  `crates/chess-core`.
- Supplied `assets/Untitled.png` (517 × 609) shown uncropped in the side panel
  beside the board on desktop and below the board on narrow screens.
- Original Rook crow coach SVG (`assets/coach/rook-crow.svg`) and brand favicon
  (`assets/brand/favicon.svg`).
- Self-hosted Fredoka and Nunito variable fonts with their SIL OFL 1.1 texts.
- Responsive CSS design tokens and layout rules down to 320 px, including
  reduced-motion handling, focus styles and a skip link.
- Native test suite: 6 core unit tests and 5 integration tests covering the
  piece-set mapping, static starting fixture, vendored SVG/license files,
  `Untitled.png` PNG dimensions and runtime hotlink checks.
- Foundation documentation: `README.md`, `CHANGELOG.md`, `CONTRIBUTING.md`,
  `docs/ARCHITECTURE.md`, `docs/PROJECT_STRUCTURE.md`, `docs/ROADMAP.md`,
  `docs/TESTING.md`, `docs/decisions/` ADRs and `THIRD_PARTY_NOTICES.md`.
- Project license for original Caw & Check code, documentation and artwork,
  with third-party exceptions documented in `THIRD_PARTY_NOTICES.md`
  (relicensed to GPL-3.0-or-later in Unreleased).
- `.gitignore` rules for build output, dependency output and common local
  editor/OS artifacts.

### Scope Notes

- Learn, Review and replay controls are present but disabled; the play screen
  is marked as a foundation preview.
- Stats display zero/Unrated placeholders. There is no player profile,
  persistence or backend.
- Browser verification at 1440 px, 820 px and 390 px passed for the foundation
  shell. No automated browser test harness is committed yet.
