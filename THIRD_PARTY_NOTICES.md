# Third-party assets and licenses

Caw & Check ships its assets locally. No third-party artwork is hotlinked at
runtime.

## Chess piece set — Sahne Chess & Checkers Pieces

- **Author:** BarioIsCoding
- **Source:** <https://github.com/BarioIsCoding/Sahne-Chess-Checkers-Pieces>
- **Pinned commit:** `62468b3105af26a571fbb0119a5f8aca48966ace`
- **Files used:** the twelve chess SVGs under `chess/`, vendored unmodified into
  `assets/pieces/sahne/`.
- **License:** MIT No Attribution (MIT-0), Copyright 2026 BarioIsCoding.
- **License text:** [`assets/pieces/sahne/LICENSE`](assets/pieces/sahne/LICENSE)
- **Provenance notes:** [`assets/pieces/sahne/README.md`](assets/pieces/sahne/README.md)

## Fonts

Two variable fonts are self-hosted so the interface looks consistent offline.
Each font's original license text is stored beside the font file.

### Fredoka

- **Source:** <https://github.com/google/fonts/tree/main/ofl/fredoka>
- **Files:** `assets/fonts/fredoka/Fredoka-Variable.ttf`,
  `assets/fonts/fredoka/OFL.txt`
- **License:** SIL Open Font License, Version 1.1.

### Nunito

- **Source:** <https://github.com/google/fonts/tree/main/ofl/nunito>
- **Files:** `assets/fonts/nunito/Nunito-Variable.ttf`,
  `assets/fonts/nunito/OFL.txt`
- **License:** SIL Open Font License, Version 1.1.

## User-provided analysis image

- `assets/Untitled.png` is the image supplied with the project brief. It is
  displayed beside the board without cropping. Ownership/licensing of this
  user-provided image is unchanged by its inclusion in the app bundle.

## Original project artwork

- `assets/coach/rook-crow.svg` (Rook, the crow coach) and
  `assets/brand/favicon.svg` were drawn for Caw & Check as original project
  artwork. They do not reproduce Duolingo's Oscar or any other third-party
  character.
- The interface icons in `src/components/icons.rs` are simple inline SVG glyphs
  authored for this project.
