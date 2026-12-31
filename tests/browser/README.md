# Browser verification harness

This directory is a development-only Playwright harness for the engine
browser-worker gates. It does not add a Node.js dependency to the shipped app.
`node_modules/`, Playwright reports and test output are ignored by Git.

## Setup

From this directory:

```powershell
npm install
npx playwright install chromium firefox
```

`playwright install` installs Playwright-managed Chromium and Firefox. The
configured `msedge-channel` and `chrome-channel` projects are separate: they
use locally installed browser channels only when an executable is found.

## Build fixtures and run

From the repository root:

```powershell
trunk build
trunk build --release
trunk build tests/browser/fixtures/transport_probe.html --dist dist-test
trunk build --release tests/browser/fixtures/transport_probe.html --dist dist-test
```

Then from this directory:

```powershell
npm test
```

The suite serves `dist/` at `http://127.0.0.1:4173` and the test-feature build
in `dist-test/` at `http://127.0.0.1:4174` with `serve-dist.mjs`. The static
server sends JavaScript as `text/javascript`, Wasm as `application/wasm`, and
adds neither COOP nor COEP headers.

The production index and production worker are built without the
`transport-probe` feature. Only `fixtures/transport_probe.html` enables it for
the main app and worker; the browser tests inspect the production and probe
bundles to confirm that the synthetic probe code is absent from production.

## Worker cache policy

Trunk 0.22.3 leaves `engine_worker_loader.js`, `engine_worker.js` and
`engine_worker_bg.wasm` unhashed. Deployments must serve all three with
revalidation (`Cache-Control: no-cache` plus validators, or `no-store`), not as
long-lived immutable assets. Hashed app bundles keep their normal immutable
caching policy.
