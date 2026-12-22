# ADR-0004: Licensing for Original Work and Third-Party Exceptions

- **Status:** Accepted
- **Date:** 2026-12-23
- **Deciders:** Project owner
- **History:** Initial foundation grant recorded as MIT; revised to
  GPL-3.0-or-later before the Rules & History milestone.

## Context

Caw & Check is published as a public open-source repository. The project needs
clear reuse terms for contributors and users that are consistent with:

- the planned use of [`shakmaty`](https://github.com/niklasf/shakmaty) for chess
  rules and history in a later milestone, which is licensed
  GPL-3.0-or-later (`shakmaty` is **not** a dependency yet, and no Rules &
  History code has been added);
- the Sahne chess-piece SVGs, licensed MIT No Attribution (MIT-0);
- the Fredoka and Nunito fonts, licensed under SIL Open Font License 1.1;
- the user-supplied `assets/Untitled.png`, whose ownership is unchanged by its
  inclusion in the project;
- original project artwork for Rook, the favicon and inline UI icons.

The initial foundation documentation declared MIT for original project work.
The agreed project direction is GPL-3.0-or-later so the project license is
compatible with the planned `shakmaty` dependency and all licensing statements
stay consistent.

## Decision

- License **original Caw & Check source code, documentation and original
  artwork** (Rook crow SVG, favicon, inline UI icons, CSS) under the **GNU
  General Public License, version 3 or later (GPL-3.0-or-later)**, copyright
  2026 Moeid Ghiady. The complete GPL-3.0 license text and project notice are
  in [`../../LICENSE`](../../LICENSE), and both Cargo packages declare
  `license = "GPL-3.0-or-later"` via workspace metadata.
- **Do not relicense third-party components.** They remain under their own
  licenses:
  - Sahne SVGs: MIT-0, upstream `LICENSE` preserved beside the files;
    attribution is not required by MIT-0 but provenance is retained.
  - Fredoka and Nunito: SIL OFL 1.1, original `OFL.txt` texts preserved beside
    the fonts; any redistribution must follow the OFL terms.
  - Rust crates and Trunk: their respective MIT/Apache-2.0/Unicode-3.0/Zlib and
    other licenses, inventoried in `THIRD_PARTY_NOTICES.md`.
- **Exclude the user-provided `assets/Untitled.png` from the project's
  GPL-3.0-or-later license.** Ownership and licensing of that image are
  unchanged; the project's license does not grant rights to reuse it separately.
- Keep [`../../THIRD_PARTY_NOTICES.md`](../../THIRD_PARTY_NOTICES.md) current
  whenever dependencies or assets change, including the third-party licenses
  and attribution requirements.
- Contributions are accepted under inbound = outbound GPL-3.0-or-later terms;
  contributors must not submit incompatible third-party material (see
  [`../../CONTRIBUTING.md`](../../CONTRIBUTING.md)).
- Future dependencies must be license-compatible with GPL-3.0-or-later; adding a
  dependency with an incompatible license requires a superseding decision.

## Consequences

### Positive

- The project license is compatible with the planned GPL-3.0-or-later
  `shakmaty` dependency without relying on a separate exception.
- The repository has clear, consistent copyleft terms for original work and
  contribution.
- Third-party assets and dependency licenses remain accurate and auditable.
- The permissively licensed runtime dependencies (MIT/Apache-2.0) and the
  MIT-0 piece set are compatible with GPL-3.0-or-later.

### Negative and risks

- GPL-3.0-or-later is a copyleft license: distributing the app or a modified
  version requires complying with the GPL, including providing the
  corresponding source and preserving notices. This is a stronger obligation
  than MIT and may deter some downstream users or companies.
- The project cannot add GPLv2-only or proprietary dependencies without a
  licensing conflict.
- The user-supplied image remains an excluded carve-out; downstream users
  cannot assume it is GPL-3.0-or-later-licensed.
- If the project owner later prefers a different license, a superseding ADR and
  a full compatibility review would be needed; existing third-party terms
  cannot be changed.

## Alternatives Considered

- **MIT License (initial foundation decision):** simple and permissive, and
  compatible with the MIT-0 piece set, but rejected for the current direction
  because it does not align with the planned GPL-3.0-or-later `shakmaty`
  dependency and the agreed project licensing direction.
- **Apache-2.0 or dual MIT/Apache-2.0:** viable for permissive projects, but not
  aligned with `shakmaty`'s GPL-3.0-or-later terms or the agreed direction.
- **GPL-2.0-only:** rejected because it is incompatible with a
  GPL-3.0-or-later-only dependency.
- **No license / source-available only:** rejected because the project is meant
  to be open source and without a license others cannot legally reuse it.
- **Applying GPL-3.0-or-later to all bundled assets:** rejected because the
  project cannot relicense third-party fonts/SVGs or the user-supplied image.

## References

- [`../../LICENSE`](../../LICENSE)
- [`../../THIRD_PARTY_NOTICES.md`](../../THIRD_PARTY_NOTICES.md)
- [`../../CONTRIBUTING.md`](../../CONTRIBUTING.md)
- [`../../assets/pieces/sahne/LICENSE`](../../assets/pieces/sahne/LICENSE)
- [`../../assets/fonts/fredoka/OFL.txt`](../../assets/fonts/fredoka/OFL.txt)
- [`../../assets/fonts/nunito/OFL.txt`](../../assets/fonts/nunito/OFL.txt)
- [`../ROADMAP.md`](../ROADMAP.md) — planned `shakmaty` rules/history milestone
