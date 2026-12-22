# ADR-0004: Licensing for Original Work and Third-Party Exceptions

- **Status:** Accepted
- **Date:** 2026-12-23
- **Deciders:** Project owner

## Context

Caw & Check is published as a public open-source repository. The project needs
clear reuse terms for contributors and users, consistent with:

- the Sahne chess-piece SVGs, licensed MIT No Attribution (MIT-0);
- the Fredoka and Nunito fonts, licensed under SIL Open Font License 1.1;
- the user-supplied `assets/Untitled.png`, whose ownership is unchanged by its
  inclusion in the project;
- original project artwork for Rook and the favicon.

The project did not previously include a top-level license or Cargo license
metadata.

## Decision

- License **original Caw & Check source code, documentation and original
  artwork** (Rook crow SVG, favicon, inline UI icons, CSS) under the **MIT
  License**, copyright 2026 Moeid Ghiady. The full text is in
  [`../../LICENSE`](../../LICENSE), and both Cargo packages declare
  `license = "MIT"` via workspace metadata.
- **Do not relicense third-party components.** They remain under their own
  licenses:
  - Sahne SVGs: MIT-0, upstream `LICENSE` preserved beside the files; attribution
    is not required by MIT-0 but provenance is retained.
  - Fredoka and Nunito: SIL OFL 1.1, original `OFL.txt` texts preserved beside
    the fonts; any redistribution must follow the OFL terms.
  - Rust crates and Trunk: their respective MIT/Apache-2.0/Unicode-3.0/Zlib and
    other licenses, inventoried in `THIRD_PARTY_NOTICES.md`.
- **Exclude the user-provided `assets/Untitled.png` from the MIT grant.**
  Ownership and licensing of that image are unchanged; the project's MIT
  license does not grant rights to reuse it separately.
- Keep [`../../THIRD_PARTY_NOTICES.md`](../../THIRD_PARTY_NOTICES.md)
  current whenever dependencies or assets change.
- Contributions are accepted under inbound = outbound MIT terms; contributors
  must not submit incompatible third-party material (see
  [`../../CONTRIBUTING.md`](../../CONTRIBUTING.md)).

## Consequences

### Positive

- The repository has clear, permissive terms for code reuse and contribution.
- Asset and dependency licenses remain accurate and auditable.
- MIT is compatible with the existing MIT-licensed Leptos ecosystem and the
  MIT-0 piece set.

### Negative and risks

- MIT requires preserving copyright and permission notices in distributions;
  this file, `LICENSE` and the dependency notices must travel with releases.
- The user-supplied image remains a carve-out; downstream users cannot assume
  it is MIT-licensed.
- If the project owner later prefers another license (for example Apache-2.0
  or dual licensing), a superseding ADR and legal review would be needed;
  existing third-party terms cannot be changed.

## Alternatives Considered

- **No license / source-available only:** rejected because the project is meant
  to be open source and without a license others cannot legally reuse it.
- **Apache-2.0 or dual MIT/Apache-2.0:** viable, especially for patent terms;
  MIT was chosen for simplicity and consistency with the existing piece-set
  license and the project's foundation metadata. This can be revisited by ADR
  before external contributions accumulate.
- **Applying MIT to all bundled assets:** rejected because the project cannot
  relicense third-party fonts/SVGs or the user-supplied image.

## References

- [`../../LICENSE`](../../LICENSE)
- [`../../THIRD_PARTY_NOTICES.md`](../../THIRD_PARTY_NOTICES.md)
- [`../../assets/pieces/sahne/LICENSE`](../../assets/pieces/sahne/LICENSE)
- [`../../assets/fonts/fredoka/OFL.txt`](../../assets/fonts/fredoka/OFL.txt)
- [`../../assets/fonts/nunito/OFL.txt`](../../assets/fonts/nunito/OFL.txt)
