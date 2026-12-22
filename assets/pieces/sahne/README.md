# Sahne Chess & Checkers Pieces

This folder vendors the twelve chess SVGs from
[BarioIsCoding/Sahne-Chess-Checkers-Pieces](https://github.com/BarioIsCoding/Sahne-Chess-Checkers-Pieces),
pinned at commit `62468b3105af26a571fbb0119a5f8aca48966ace`.

- Source path in the upstream repository: `chess/`
- Files copied without modification: `bb`, `bk`, `bn`, `bp`, `bq`, `br`, `wb`, `wk`, `wn`, `wp`, `wq`, `wr` (`.svg`)
- License: MIT No Attribution (MIT-0), Copyright 2026 BarioIsCoding
- The upstream license text is preserved verbatim in [`LICENSE`](./LICENSE).

These files are copied into the application bundle at build time. Nothing is
fetched from GitHub or any other remote host at runtime.

Caw & Check's board component requests artwork through `Piece::asset_path`
and `PieceSet` in `crates/chess-core/src/pieces.rs`; it does not hard-code
piece filenames.
