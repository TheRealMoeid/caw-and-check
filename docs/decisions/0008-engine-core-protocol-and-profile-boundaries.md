# ADR-0008: Custom Engine Core Behind a Versioned Protocol and Replaceable Kernel

- **Status:** Accepted (Engine Core milestone)
- **Date:** 2026-12-30
- **Revised:** 2026-12-31 (repetition-aware TT context, optional claimable draws, history validation)
- **Implementation status updated:** 2027-01-01 (see below)
- **Deciders:** Project owner

## Implementation Status Update (2027-01-01)

This update records later implementation status without rewriting the December
2026 Engine Core decision preserved below.

- **Engine Core merged:** PR #3 merged `feat/engine-core` into
  `feature/foundation` at merge commit
  `2cb73465ef7c0c0b2243fd09aad3f3abed1b9818` (2026-12-31).
- **App consumption:** on `wasm32`, the root app now directly consumes
  `caw-and-check-engine-protocol` and `caw-and-check-engine-wire` (plus
  `wasm-bindgen`/browser bindings) to carry versioned transport messages. It
  still does **not** depend on `caw-and-check-engine`, and there is no
  main-thread search fallback.
- **Worker packaging and transport:** Engine Browser Gates 1–2, merged into
  `feature/foundation` through PR #4 (merge commit
  `9d67ff1cf2e30eeddb2efe93bf23cb102106df4f`), add the separate Trunk-built
  `caw-and-check-engine-worker` package, the wire envelope/`BigInt` codec and an
  app-side lazy `WorkerEngine` service. This is packaging and transport only:
  the worker has no engine search handler yet, it rejects production
  `SearchRequest` messages with `unsupported_message`, and `ComputerSession`,
  preview computer mode, `PlayState`/UI integration, pair-takeback integration
  and physical Android performance tests remain unimplemented. See
  [ADR-0009](0009-browser-worker-and-bigint-transport.md). The full Engine
  Browser milestone is not complete.
- **Historical scope:** statements below about the app not depending on the
  protocol, about browser reachability not existing, or about no browser worker
  describe the Engine Core milestone (and earlier) as of 2026-12-30/31, not the
  current `feature/foundation` architecture.

## Context

The Rules & History foundation already exposes a Shakmaty-backed `Position`
and `Game`. The next product steps need a chess opponent, eventually with 30
distinct difficulty profiles and a long-term ambition that Level 30 offers a
genuine Grandmaster-level challenge. Those later goals must not force a second
rules implementation, couple the engine to Leptos/DOM code, or tie character
identity to chess strength.

Before investing in advanced search, neural networks or a 30-level ladder, the
project needed a small, measurable pure-Rust baseline and a stable boundary
that a later engine kernel (or browser worker) could implement without
rewriting the UI. Relevant constraints:

- The browser app will later load the engine lazily in a Web Worker; the
  protocol must be plain serializable data with correlation fields for stale
  result rejection.
- Search must be deterministic under fixed limits/clock/cancellation and must
  be testable natively without a browser.
- The engine must build with `caw-and-check-core` as its only rules source.
- A future browser worker is expected to use a host-provided clock; native
  `Instant` must not be required for a WebAssembly library build.
- RustyNNUE was evaluated as a possible external engine/reference; its
  integration is not part of this milestone.

## Decision

### Crates and dependency direction

1. **`caw-and-check-core`** remains the single rules/domain source. It gains
   only engine-supporting primitives that belong to rules/history:
   fixed-capacity `MoveList` (using `arrayvec`), allocation-light
   `Position::legal_moves_list()`, `Position::pieces()`, Zobrist
   `Position::position_key()` (Shakmaty `Zobrist64`, legal en passant only),
   `Position::play_generated()` for search hot paths, and `Game::positions()`.
   It still knows nothing about engines or profiles.
2. **`caw-and-check-engine-protocol`** contains only plain serializable
   identifiers, limits, requests, results, diagnostics, errors and stop
   reasons. It has no chess rules, search, browser APIs or character data.
   `PROTOCOL_VERSION = 1`; `LevelId` is validated to `1..=30`; `ProfileId` is a
   separate validated identifier; `MAX_SEARCH_DEPTH = 32` is an abuse/stack
   bound, not a difficulty ceiling. Every response echoes `request_id`,
   `generation`, `game_id` and `ply` for stale-result rejection.
   `history_keys` must be non-empty, end with the current position key, and
   have length exactly `ply + 1`; malformed histories are rejected with
   `InvalidHistoryKeys`.
3. **`caw-and-check-engine`** is a pure-Rust baseline implementation that
   depends only on core and protocol. It has no Leptos, DOM, threading,
   persistence or character dependency. `Clock` and `CancellationToken` are
   injected traits; native `SystemClock` is compiled only for non-Wasm targets,
   so the engine and protocol libraries compile for
   `wasm32-unknown-unknown` without a host clock.
4. The **root app does not depend on the engine** and, at the Engine Core
   milestone, **did not yet depend on the protocol**. Binding a lazy worker and
   preview computer mode is the separate, subsequent `feat/engine-browser`
   milestone. (Current status differs for protocol/wire types on `wasm32`; see
   the 2027-01-01 implementation-status update above.)

### Baseline search, evaluation and limits

- Iterative-deepening alpha-beta/PVS with quiescence search, check evasions in
  quiescence, transposition table, MVV-LVA/killer/history move ordering and a
  classical tapered evaluation (material, mirrored piece-square tables, bishop
  pair, doubled/isolated pawns, small tempo bonus).
- Transposition table is fixed at construction from a **4 MiB budget**, rounded
  down to a power-of-two slot count and entry allocation (currently 2.5 MiB /
  65,536 entries with the 40-byte context-aware entry). It is generation-tagged,
  full-key verified, and halfmove-clock plus repetition-context fingerprinted;
  zero bytes disables it. Score cutoffs require the context fingerprint to
  match, while cached `best_move` remains usable for ordering across contexts
  because a legal move is still legal in the same position. All nodes,
  including root entries, may be cached with that context; there is no
  `draw_affected` suppression. Principal-variation extraction also checks the
  halfmove clock and repetition context at each followed move, stopping rather
  than following a legal cached move from another history. The table is
  direct-mapped, so collisions can evict entries and truncate a reported
  principal variation without affecting move legality or score use.
- Draw and terminal handling: threefold repetition and the 50-move rule
  (`halfmove_clock >= 100`) are optional zero-score claim actions for the side
  to move inside the search tree; the side may decline a claim and search
  legal moves, so a winning side plays on and a losing side may claim. Fivefold
  repetition, the 75-move rule (`halfmove_clock >= 150`) and insufficient
  material are automatic draws that score zero immediately unless the side to
  move is checkmated (checkmate has precedence even when a quiet mating move
  crosses the 50-move or 75-move threshold). At the root, no legal move
  (checkmate/stalemate), insufficient material, 75-move or fivefold repetition
  is terminal and returns no move. Claimable draws at the root are not terminal
  and the root never returns or executes a draw-claim action; it searches legal
  moves only. Claimable internal-node actions model the option to claim, but
  intended-move claims and a root claim action remain outside the engine/UI
  scope.
- Limits: maximum depth, maximum nodes, soft time (between iterations) and
  hard time (inside search), plus cooperative cancellation. A valid request
  always returns either a legal move or a structured error; zero budgets and
  early cancellation return the deterministic first legal fallback move. The
  node ceiling is never exceeded. Errors are structured (`UnsupportedProtocolVersion`,
  `InvalidPosition`, `InvalidHistoryKeys`, `UnknownProfile`, `InvalidLimits`,
  `InternalError`).
- Profile registry: only implemented profiles are registered. Built-in
  `preview-baseline` is **unnumbered** (`level() == None`) with defaults
  `max_depth = 8`, `max_nodes = 1_500_000`, `soft_time_ms = 400`,
  `hard_time_ms = 1_200`. Per-request limits override the profile; an explicit
  zero is a real zero budget. No 30-level ladder, human-like style model,
  opening book, tablebase, NNUE, parallel search or advanced pruning is
  implemented.

### Research and deferred foundations

- **RustyNNUE remains research/reference only and is not integrated.** It is
  GPL-3.0-or-later, relatively new and unverified for this project, distributed
  as a binary with its own board representation (340,270,184-byte `net8.bin`),
  uses Lazy SMP/x86 SIMD, and has no demonstrated browser/WebAssembly build.
  Its license is compatible with the project, but none of its code or weights
  are in this repository or dependency graph.
- Existing engines are design references and possible offline calibration
  anchors only; they are not the project kernel. The protocol is intended to
  allow a future kernel replacement without changing UI-facing messages.
- No browser worker, computer-opponent UI, numbered ladder, coach dialogue or
  30-level calibration is part of this milestone.

## Early Performance Assessment

Measured on 2026-12-31 with a native release build on Windows 11 Pro (build
26200), AMD Ryzen 7 6800H (8 cores/16 logical threads, 3.2 GHz max), 15.2 GB
usable RAM, Rust 1.100.1, default 4 MiB table budget (actual allocation reported
by `engine-bench`: 2,621,440 bytes / 65,536 entries), single-threaded search.
These are development observations, not guarantees; WebAssembly/browser speed
was not yet measured (only compilation was checked).

Depth 6 (`engine-bench` defaults, soft 60 s / hard 120 s / 10M node cap; all
positions completed depth 6):

| Position | Time | Nodes | Best move | Score |
| --- | ---: | ---: | --- | --- |
| startpos | 39 ms | 60,757 | `b1c3` | +10 cp |
| kiwipete | 376 ms | 558,808 | `e2a6` | +44 cp |
| scholar's mate in 1 | 121 ms | 223,449 | `h5f7` | mate in 1 |
| middlegame | 359 ms | 575,643 | `d3d4` | +23 cp |
| pawn endgame | 1 ms | 4,689 | `d4e5` | +45 cp |
| queen endgame | 13 ms | 42,679 | `e1e2` | +960 cp |

Depth 7 (soft 10 s / hard 20 s / 3M node cap; all completed depth 7):
startpos 269 ms / 448,354 nodes (`e2e4`, +25 cp); kiwipete 1,790 ms / 2,671,527
nodes (`d5e6`, +26 cp; PV truncated to one move by table eviction); scholar's
mate 478 ms / 856,834 nodes (mate in 1); middlegame 2,346 ms / 2,271,645 nodes
(`d3d4`, +13 cp); pawn endgame 6 ms / 12,319 nodes (`d4e5`, +40 cp); queen
endgame 272 ms / 394,790 nodes (`e1e2`, +958 cp). Native throughput was roughly
0.97–1.85 million nodes/second in this sample.

Assessment: the baseline is fast enough and sound enough to proceed with the
bounded worker integration and preview opponent milestone, and to serve as a
calibration baseline later. It is **not** evidence of Grandmaster strength,
does not establish any Caw rating, and does not validate a 30-level difficulty
ladder; those require separate calibration and likely stronger search/eval
work.

## Consequences

### Positive

- The UI-facing contract is versioned, serializable and replaceable; a stronger
  kernel can be swapped behind the protocol without touching components.
- Rules stay single-sourced in `caw-and-check-core`/Shakmaty.
- Search behavior is testable with deterministic clocks/cancellation and
  bounded memory, and the engine/protocol libraries already compile for
  `wasm32-unknown-unknown`.
- Profiles, levels and character identity are structurally separate; ratings
  are not embedded in engine types.

### Negative and risks

- The engine is not yet reachable from the browser; no computer opponent UI or
  worker exists in this milestone.
- A 4 MiB transposition table is a fixed per-engine memory budget that must be
  accounted for in the later worker memory plan.
- The baseline is intentionally simple: direct-mapped TT collisions can
  truncate PVs, search is single-threaded and classical, and there is no
  opening book, tablebase or NNUE.
- Any future kernel or NNUE assessment must re-check WebAssembly build size,
  memory, SIMD/thread assumptions and GPL-3.0-or-later notice obligations.

## Alternatives Considered

- **Integrate an existing engine or RustyNNUE now:** rejected for this
  milestone; external engines remain design references/possible calibration
  anchors, and RustyNNUE lacks a demonstrated Wasm path and would add a large
  binary/own board representation before the protocol and baseline are proven.
- **Let Leptos/UI call the engine directly:** rejected; it would couple search
  to components and prevent a lazy worker or kernel swap later.
- **Put engine types in core or the UI crate:** rejected; core must remain
  rules-only, and the protocol must stay plain serializable data.
- **Write a second move generator inside the engine:** rejected; the engine
  uses `caw-and-check-core` on Shakmaty so there is one rules implementation.
- **Add advanced pruning, NNUE, books, tablebases or threads immediately:**
  deferred until the baseline is wired to the browser and measured against
  actual product requirements and calibration evidence.

## References

- [`../ARCHITECTURE.md`](../ARCHITECTURE.md)
- [`../PROJECT_STRUCTURE.md`](../PROJECT_STRUCTURE.md)
- [`../TESTING.md`](../TESTING.md)
- [`0005-live-state-and-coach-decoupling.md`](0005-live-state-and-coach-decoupling.md)
- [`0006-shakmaty-rules-and-draws.md`](0006-shakmaty-rules-and-draws.md)
- [`0009-browser-worker-and-bigint-transport.md`](0009-browser-worker-and-bigint-transport.md)
- [`../../crates/engine-protocol/src/lib.rs`](../../crates/engine-protocol/src/lib.rs)
- [`../../crates/engine/src/lib.rs`](../../crates/engine/src/lib.rs)
- [`../../crates/engine/src/bin/engine-bench.rs`](../../crates/engine/src/bin/engine-bench.rs)
