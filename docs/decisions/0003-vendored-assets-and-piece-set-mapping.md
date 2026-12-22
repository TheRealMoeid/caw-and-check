# ADR-0003: Vendored Local Assets, Self-Hosted Fonts and Piece-Set Mapping

- **Status:** Accepted
- **Date:** 2026-12-22
- **Deciders:** Project owner

## Context

Caw & Check must display a complete styling and chess-piece set locally in the
browser, with no runtime third-party requests. The visual brief specifies the
12 Sahne chess SVGs from BarioIsCoding (MIT-0), an original crow coach character,
and a user-supplied analysis image (`Untitled.png`). Board components should
not hard-code piece filenames so additional piece sets remain possible later.

## Decision

- Vendor the **12 Sahne SVGs** unmodified under `assets/pieces/sahne/` from
  upstream commit `62468b3105af26a571fbb0119a5f8aca48966ace`, including the
  untouched upstream MIT-0 `LICENSE` and a provenance `README.md`.
- Centralize piece identity and artwork lookup in
  `crates/chess-core/src/pieces.rs`:
  - `Color`, `PieceKind`, `Piece`, `PieceSet`, `ACTIVE_PIECE_SET`;
  - `Piece::asset_path(set)` returns a browser-relative local path such as
    `assets/pieces/sahne/wk.svg`.
  - Board rendering (`src/board.rs`) only calls `Piece::asset_path`; it never
    writes piece filenames directly.
- Self-host **Fredoka** and **Nunito** variable fonts under `assets/fonts/`
  with their SIL OFL 1.1 texts; reference them only through CSS `@font-face`.
  For reproducibility, the vendored files were verified byte-identical to
  pinned upstream `google/fonts` revisions recorded in
  `THIRD_PARTY_NOTICES.md`.
- Copy the supplied `Untitled.png` unchanged into `assets/Untitled.png` and
  display it at intrinsic aspect ratio (`width: 100%; height: auto`, no crop)
  in the analysis side panel; verify its PNG signature and 517 × 609 dimensions
  in a native test.
- Draw original SVG artwork for Rook (`assets/coach/rook-crow.svg`) and the
  favicon (`assets/brand/favicon.svg`). Do not copy Duolingo's Oscar or any
  other third-party character, and do not substitute Unicode or custom-drawn
  chess pieces for the licensed SVG set.
- Add a native test that scans `src/` and `styles/` for `http://`/`https://`
  and checks vendored piece files for remote references.

## Consequences

### Positive

- The app is self-contained and works offline once loaded from its own origin;
  there are no broken third-party hotlinks or font privacy concerns.
- Piece artwork can be swapped by adding a `PieceSet` variant and folder
  without touching board layout logic.
- Asset licensing and provenance are auditable in the repository.

### Negative and risks

- Bundled assets increase repository and `dist/` size.
- Updating fonts or piece artwork requires updating provenance notes and
  `THIRD_PARTY_NOTICES.md`.
- The user-supplied image's reuse rights remain with its owner; it is not
  automatically licensed under the project's GPL-3.0-or-later license.

## Alternatives Considered

- **Hotlinking GitHub/Google Fonts/CDN assets:** rejected for privacy,
  reliability, offline behavior and the explicit requirement to vendor assets.
- **Unicode chess glyphs or CSS/Canvas-drawn pieces:** rejected by the visual
  brief; the Sahne SVG set provides consistent high-quality artwork.
- **Runtime fetching of pieces/fonts from a server:** rejected; v1 is a static
  client app with no backend.
- **Hard-coding SVG filenames in `board.rs`:** rejected to keep piece sets
  replaceable and asset mapping testable in the core crate.

## References

- [`../../assets/pieces/sahne/README.md`](../../assets/pieces/sahne/README.md)
- [`../../THIRD_PARTY_NOTICES.md`](../../THIRD_PARTY_NOTICES.md)
- [`../ARCHITECTURE.md`](../ARCHITECTURE.md)
