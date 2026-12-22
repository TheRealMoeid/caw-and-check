# Changelog

All notable changes to Caw & Check are recorded in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and the project aims to follow [Semantic Versioning](https://semver.org/).
Entries describe only work that is actually present in the repository; planned
work lives in [`docs/ROADMAP.md`](docs/ROADMAP.md).

## [Unreleased]

### Changed

- Relicensed original Caw & Check code, documentation and original artwork
  from MIT to the GNU General Public License, version 3 or later
  (GPL-3.0-or-later), aligning with the planned `shakmaty` dependency. The full
  GPL-3.0 text and project notice are now in `LICENSE`, and Cargo metadata
  declares `GPL-3.0-or-later`. Third-party components remain under their own
  licenses (including MIT-0 chess pieces and SIL OFL 1.1 fonts);
  `assets/Untitled.png` remains excluded from the project's license. `shakmaty`
  is still not a dependency and no Rules & History code has been added.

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
