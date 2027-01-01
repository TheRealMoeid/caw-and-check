# Architecture Decision Records

This directory records significant architectural, technology and licensing
decisions for Caw & Check. Each record explains the context, the decision,
its consequences and alternatives considered. ADRs describe decisions that
affect future work; planned features are clearly marked as not implemented.

## Index

| ADR | Decision | Status | Date |
| --- | --- | --- | --- |
| [0001](0001-rust-leptos-wasm-trunk.md) | Rust, Leptos CSR, WebAssembly and Trunk for a client-only browser app | Accepted | 2026-12-22 |
| [0002](0002-workspace-root-app-pure-core.md) | Root app package plus pure `caw-and-check-core` workspace member | Accepted | 2026-12-22 |
| [0003](0003-vendored-assets-and-piece-set-mapping.md) | Vendored local assets, self-hosted fonts and piece-set mapping | Accepted | 2026-12-22 |
| [0004](0004-licensing.md) | GPL-3.0-or-later licensing for original work with third-party exceptions and image exclusion | Accepted | 2026-12-23 |
| [0005](0005-live-state-and-coach-decoupling.md) | Separate live state from review history and bot strength from coach identity; 30-level product direction and internal-only rating hypotheses | Accepted (live/review separation and character-free engine profile model implemented; roster/dialogue remain design contracts) | 2026-12-22 (updated 2026-12-30) |
| [0006](0006-shakmaty-rules-and-draws.md) | Use Shakmaty in the core crate for rules, FIDE-aware position equality and draw handling, with documented claim limitations | Accepted | 2026-12-29 |
| [0007](0007-history-review-takeback.md) | Authoritative live `Game`, read-only `ReviewCursor`, explicit takeback/new-game confirmation and local-only history UI | Accepted | 2026-12-29 |
| [0008](0008-engine-core-protocol-and-profile-boundaries.md) | Custom pure-Rust baseline engine behind versioned protocol and profile boundaries, with core as the only rules source and RustyNNUE deferred to research/reference | Accepted (Engine Core milestone; implementation status updated 2027-01-01) | 2026-12-30 |
| [0009](0009-browser-worker-and-bigint-transport.md) | Separate lazy Trunk-built module Worker, versioned `engine-wire` envelope with `BigInt` structured-clone transport, test-only probes, and approved terminate/recreate cancellation direction | Accepted (Engine Browser Gates 1–2 packaging/transport implemented; engine search, `ComputerSession`, UI integration and Android validation remain unimplemented) | 2027-01-01 |

## Convention

- Records are numbered sequentially: `NNNN-short-title.md`.
- Use status values such as **Proposed**, **Accepted**, **Superseded** or
  **Rejected**. If a decision changes, keep the old record and add a new one
  that explains the replacement; update the index.
- A record should include: status, date, context, decision, consequences
  (positive and negative/risks) and alternatives considered.
- Update [`../ARCHITECTURE.md`](../ARCHITECTURE.md), [`../../README.md`](../../README.md),
  [`../TESTING.md`](../TESTING.md), [`../ROADMAP.md`](../ROADMAP.md) and
  [`../../THIRD_PARTY_NOTICES.md`](../../THIRD_PARTY_NOTICES.md) when the
  decision affects them.
