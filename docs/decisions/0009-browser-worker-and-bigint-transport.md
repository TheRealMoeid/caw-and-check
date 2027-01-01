# ADR-0009: Browser Worker Packaging and BigInt Wire Transport

- **Status:** Accepted (Engine Browser Gates 1–2 packaging and transport implemented; engine search, `ComputerSession`, UI integration and Android performance validation not implemented)
- **Date:** 2027-01-01
- **Deciders:** Project owner
- **Milestone:** Engine Browser (Gates 1–2)
- **Related:** [ADR-0001](0001-rust-leptos-wasm-trunk.md), [ADR-0008](0008-engine-core-protocol-and-profile-boundaries.md)

## Context

[ADR-0008](0008-engine-core-protocol-and-profile-boundaries.md) delivered a
pure-Rust baseline engine and plain serializable protocol v1, but no browser
connection. Engine Core was merged into `feature/foundation` through PR #3 at
merge commit `2cb73465ef7c0c0b2243fd09aad3f3abed1b9818`. The Engine Browser
milestone must run engine work off the UI thread while keeping the rules in
`caw-and-check-core` and the protocol boundary replaceable.

Protocol v1 uses 64-bit integer fields for request/generation/game/ply
correlation, limits and history keys. JavaScript `Number` cannot represent all
`u64` values exactly, so a JSON or plain-number transport could silently change
correlation fields or boundary values. The transport also needs to keep
protocol v1 unchanged, avoid requiring cross-origin isolation, and prevent a
synchronous WebAssembly search from blocking the UI thread.

Gates 1–2 scope is deliberately limited to worker packaging, the wire
transport and testability. Engine search execution, the controller, UI
integration and physical-device performance validation are later work. This
record distinguishes the approved design contracts and implemented Gates 1–2
pieces from those remaining items.

## Decision

### Separate lazy Dedicated module Worker

- Add a separate `caw-and-check-engine-worker` package under
  `crates/engine-worker/`, compiled by Trunk as a dedicated module Web Worker
  (`data-type="worker"`, loader shim and `web` bindgen target). It is not
  imported or executed on the main thread.
- The app crate does **not** depend on `caw-and-check-engine`. On `wasm32` it
  consumes `caw-and-check-engine-protocol` and `caw-and-check-engine-wire`
  directly and owns a lazy worker service in `src/engine/worker.rs`.
- `WorkerEngine` starts inertly, creates at most one dedicated module `Worker`
  from root-relative `/engine_worker_loader.js` only when started, tracks
  `Absent`/`Starting`/`Ready`/`Busy`/`Failed`/`Disposed`, permits one in-flight
  message, fails closed on worker errors or malformed messages, and terminates
  the Worker on `dispose()` or drop. The service is not yet connected to
  `PlayState` or the UI, and loading the production page does not fetch or
  start the worker.
- The worker installs one message handler, sends a typed `Ready` envelope with
  `wire_version: 1` and `protocol_version: 1`, validates incoming envelope
  versions and kinds, and replies with structured `WireError` values for
  malformed, unsupported or version-mismatched messages. There is no search
  handler in this gate: production `SearchRequest` messages receive
  `unsupported_message` (`engine search is not implemented in this worker
  build`). The test-only probe feature provides synthetic responses instead.

### Worker assets and stable filenames

- Trunk 0.22.3 emits the worker under the stable, unhashed filenames
  `engine_worker_loader.js`, `engine_worker.js` and `engine_worker_bg.wasm`.
  These names are accepted so the root loader and browser harness can address
  the worker directly and deterministically.
- Because the names are stable, the host must serve all three with
  revalidation (`Cache-Control: no-cache` with `ETag`/`Last-Modified`, or
  `no-store`), not as long-lived immutable assets. An old loader, JavaScript
  wrapper and Wasm module must not be mixed across deployments. Hashed app
  bundles retain their normal immutable caching policy.
- Deployment is root-only: the loader and worker URLs are root-relative, and
  subpath deployment is not supported or claimed. Hosts must serve JavaScript as
  `text/javascript` and Wasm as `application/wasm`.

### Shared wire envelope and BigInt codec

- Add `caw-and-check-engine-wire` under `crates/engine-wire/` as a boundary
  adapter around **unchanged protocol v1** types. `WIRE_VERSION = 1` adds an
  outer `WireEnvelope` with `wire_version`, `kind` (`ready`,
  `search_request`, `search_response` or `error`), optional protocol
  version/request/response/error payloads, and transport error categories
  (`unsupported_wire_version`, `unsupported_message`, `malformed_message`,
  `serialization_failed`). Wire changes use the wire version independently of
  protocol schema changes.
- The wire crate depends on protocol and `serde`; on `wasm32` it uses
  `serde-wasm-bindgen` and `wasm-bindgen`. It never depends on the engine, rules
  or character data.
- On `wasm32`, the codec constructs
  `serde_wasm_bindgen::Serializer::new()`
  `.serialize_large_number_types_as_bigints(true)`
  `.serialize_maps_as_objects(true)`. All 64-bit and pointer-sized integer
  types cross as JavaScript `BigInt`; flattened protocol structs such as
  `SearchResponse` remain plain objects with named fields rather than ES `Map`
  instances.
- Messages cross `postMessage` by **structured clone**. Protocol messages are
  never serialized to JSON. `serde-wasm-bindgen` is used only to convert
  between Rust values and structured-clone-compatible JavaScript values.

### Test-only transport probe

- The `transport-probe` feature on the wire/worker crates and app fixture adds
  six synthetic fixtures for `0`, `1`, 2^53−1, 2^53, 2^63 and `u64::MAX`.
  They verify exact `u64` boundary survival through the real codec path:
  Rust → JavaScript → Worker → Rust → JavaScript → Rust, including correlation
  fields, limits, history keys and response values.
- Probe exports and synthetic worker responses are compiled only when
  `transport-probe` is enabled. Only
  `tests/browser/fixtures/transport_probe.html` enables it for the fixture
  app/worker build (`dist-test/`). Production `dist/` app and worker bundles
  must contain no probe code and must reject production `SearchRequest`
  messages as unsupported.
- Browser verification is a development-only Playwright harness under
  `tests/browser/` (`@playwright/test 1.66.1`, `npm ci`), not a shipped
  dependency. It covers root worker assets/MIME types, absence of isolation
  headers, lazy module-worker startup and `Ready`, production probe exclusion
  and the `BigInt` boundary round-trips. Observed evidence: debug and release
  builds each passed 18 tests (6 tests × 3 projects) using Playwright-managed
  Chromium, Playwright-managed Firefox and installed Microsoft Edge
  159.0.4402.78. Installed Google Chrome was unavailable and was not tested;
  physical Android testing has not been run.

### Deployment isolation

- Use the normal root deployment model only. **No COOP/COEP headers and no
  SharedArrayBuffer or cross-origin isolation are required.** The worker uses a
  dedicated module worker, not shared memory or threads.
- There is **no main-thread search fallback**. If the worker cannot be created,
  fails, or is disposed, the service reports failure rather than running engine
  work on the UI thread.

### Approved v1 cancellation direction (not implemented)

The accepted v1 design direction for cancelling a running search is to
**terminate and recreate the Worker**. A synchronous Wasm search cannot process
a queued cancellation message while it is running, so cooperative message-based
cancellation is insufficient. Terminating stops the search immediately and
recreation restores a clean worker; the accepted cost is loss of the warm
engine state and transposition table and the startup cost of recreating the
worker/Wasm instance.

This is an **approved design contract, not implemented behavior** in Gates 1–2.
The current worker has no search handler, and the existing `dispose()`/drop
termination is lifecycle cleanup, not search cancellation. The engine's
`CancellationToken` remains available once a search handler is wired in, but
the worker-level termination/recreation path and stale-result handling still
need implementation and tests. Response correlation fields
(`request_id`, `generation`, `game_id`, `ply`) remain the protocol v1
stale-result rejection contract.

### Implemented versus not implemented in Gates 1–2

**Implemented:** separate worker package and Trunk packaging; stable worker
assets; typed `Ready` handshake and structured transport errors; wire envelope
version 1 around protocol v1; `serde-wasm-bindgen` BigInt/structured-clone
codec; app-side lazy `WorkerEngine` service (not called by the UI); test-only
`transport-probe` fixtures and production exclusion checks; the
development-only Playwright harness and debug/release browser evidence above.

**Not implemented:** engine search execution in the worker; `ComputerSession`;
preview computer mode (human White, computer Black, unnumbered, no rating or
ladder position); `PlayState`/UI integration; pair-takeback integration;
worker termination/recreation search cancellation; physical Android
performance tests, including the Samsung Galaxy A52s 5G. The full Engine
Browser milestone is therefore **not complete**.

## Consequences

### Positive

- Engine work is architected to run off the UI thread behind a lazy, dedicated
  worker boundary, with no main-thread fallback and no shared-memory/isolation
  requirement.
- Protocol v1 stays unchanged and plain serializable; transport concerns are
  isolated in `engine-wire` with an independent `wire_version`.
- `BigInt` plus structured clone preserves exact 64-bit values at the
  JavaScript boundary without a JSON precision loss or custom JSON encoding.
- The worker package can evolve independently of the app and later host the
  engine search handler without giving the app a direct engine dependency.
- Development-only fixtures and browser tests catch probe leakage, packaging
  and boundary regressions before search/UI work builds on them.

### Negative and risks

- Stable unhashed worker filenames require correct cache revalidation on every
  deployment; misconfiguration can mix asset versions or leave stale worker
  code cached.
- Root-only deployment and root-relative worker URLs limit hosting layouts;
  `BigInt`, module workers and structured clone assume a modern browser and
  there is no legacy fallback.
- Terminating and recreating the worker loses the warm engine/transposition
  table and adds startup latency on cancellation once search is implemented.
- `serde-wasm-bindgen` adds a runtime codec dependency and requires disciplined
  version handling when both protocol and wire schemas evolve; JS consumers
  must expect `BigInt` values where 64-bit integers cross the boundary.
- Gates 1–2 do not yet prove engine search latency, memory bounds in a real
  browser, stale-result behavior or physical Android performance; the test
  harness currently validates packaging and transport only.

## Alternatives Considered

- **Run the engine on the main thread or add a fallback:** rejected because
  synchronous search would block the UI and violate the worker-only contract.
- **JSON messages with string or split-number encoding for 64-bit values:**
  rejected as the protocol transport because it adds conversion layers, size
  and precision risks; structured clone with `serde-wasm-bindgen` BigInt keeps
  exact values with less custom code. JSON remains acceptable only where
  already used for native protocol tests, not for browser/worker messages.
- **Put transport concerns into protocol v1 or change protocol types:** rejected
  because protocol v1 is the stable plain-data contract and transport evolution
  should bump an independent wire version.
- **Require COOP/COEP and SharedArrayBuffer for threads or shared-memory
  cancellation:** rejected for v1 deployment simplicity and compatibility;
  termination/recreation is the approved cancellation direction instead.
- **Try to cancel only by posting a message to a busy worker:** rejected for
  synchronous search because the worker event loop cannot service the message
  until the search yields; it is retained only as a cooperative mechanism once
  a search handler exists, not as sufficient external cancellation.
- **Content-hashed worker filenames or a custom build step:** not chosen for
  Gates 1–2; stable Trunk output filenames plus a documented revalidation
  requirement keep packaging and the browser harness simple. Revisit if asset
  caching becomes a deployment risk.
- **Expose probe code in production behind runtime configuration:** rejected;
  compile-time feature gating and production-bundle checks keep synthetic
  fixtures and test-only API surface out of shipped builds.

## Compatibility Limitations

- Wire envelope version 1 supports only the message kinds and protocol v1
  payloads listed above. Unknown wire versions, malformed values and
  unsupported kinds receive structured errors; there is no backward
  compatibility shim for earlier wire envelopes.
- Worker loading relies on module Worker support, root-relative URLs and
  `BigInt`; deployment under a subpath is not supported. JavaScript must be
  served as `text/javascript` and Wasm as `application/wasm`.
- The harness has evidence from Playwright-managed Chromium, Playwright-managed
  Firefox and installed Microsoft Edge 159.0.4402.78 only; installed Google
  Chrome was unavailable, and physical Android devices have not been tested.
- The production worker has no engine search handler; `SearchRequest` produces
  an `unsupported_message` error. There is no `ComputerSession`, UI integration
  or search cancellation implementation yet.

## Remaining Work

- Implement the worker search handler using `caw-and-check-engine` behind
  protocol v1/wire version 1, with fixed memory bounds and stale-result
  rejection.
- Implement and verify worker termination/recreation cancellation, including
  worker lifecycle cleanup and recovery after termination.
- Add `ComputerSession`, preview computer mode (human White, computer Black,
  unnumbered, no rating or ladder position), `PlayState`/UI integration and
  pair-takeback integration.
- Extend browser tests beyond worker packaging/transport, and run physical
  Android performance and thermal/battery validation including the Samsung
  Galaxy A52s 5G with exact device conditions recorded.

## References

- [`../ARCHITECTURE.md`](../ARCHITECTURE.md)
- [`../PROJECT_STRUCTURE.md`](../PROJECT_STRUCTURE.md)
- [`../TESTING.md`](../TESTING.md)
- [`../ROADMAP.md`](../ROADMAP.md)
- [`../../THIRD_PARTY_NOTICES.md`](../../THIRD_PARTY_NOTICES.md)
- [`0008-engine-core-protocol-and-profile-boundaries.md`](0008-engine-core-protocol-and-profile-boundaries.md)
- [`../../crates/engine-wire/src/lib.rs`](../../crates/engine-wire/src/lib.rs)
- [`../../crates/engine-worker/src/main.rs`](../../crates/engine-worker/src/main.rs)
- [`../../src/engine/worker.rs`](../../src/engine/worker.rs)
- [`../../tests/browser/README.md`](../../tests/browser/README.md)
