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
| [0005](0005-live-state-and-coach-decoupling.md) | Separate live state from review history and bot strength from coach identity | Accepted (design contract; not implemented) | 2026-12-22 |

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
