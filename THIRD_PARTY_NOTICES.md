# Third-Party Notices

Caw & Check is open source under the [GNU General Public License, version 3 or
later (GPL-3.0-or-later)](LICENSE) for its original code, documentation and
original artwork, copyright 2026 Moeid Ghiady. Third-party components listed
below are not relicensed by the project's license and remain under their own
licenses. This file records the third-party assets, tools and dependencies used
by the project, their sources, versions or commits, licenses and attribution
requirements. It is updated in the same milestone as any dependency or asset
change.

Nothing in this repository is hotlinked at runtime: all assets needed by the
app are vendored under `assets/` and copied into `dist/` by Trunk. `LICENSE`
and `THIRD_PARTY_NOTICES.md` are also copied into `dist/` and embedded in the
in-app About & licenses dialog.

## Bundled Assets

### Sahne Chess & Checkers Pieces (12 chess-piece SVGs)

- **Author:** BarioIsCoding
- **Source:** <https://github.com/BarioIsCoding/Sahne-Chess-Checkers-Pieces>
- **Pinned commit:** `62468b3105af26a571fbb0119a5f8aca48966ace`
- **Source folder:** <https://github.com/BarioIsCoding/Sahne-Chess-Checkers-Pieces/tree/62468b3105af26a571fbb0119a5f8aca48966ace/chess>
- **Files used:** the twelve unmodified chess SVGs under `chess/` —
  `bb.svg`, `bk.svg`, `bn.svg`, `bp.svg`, `bq.svg`, `br.svg`, `wb.svg`,
  `wk.svg`, `wn.svg`, `wp.svg`, `wq.svg`, `wr.svg` — vendored at
  `assets/pieces/sahne/`.
- **License:** MIT No Attribution (MIT-0), Copyright 2026 BarioIsCoding.
- **License text:** [`assets/pieces/sahne/LICENSE`](assets/pieces/sahne/LICENSE)
- **Provenance notes:** [`assets/pieces/sahne/README.md`](assets/pieces/sahne/README.md)
- **Attribution requirements:** MIT-0 requires no attribution. The project
  retains the author, source, commit and license text for provenance and
  transparency.
- **Runtime path:** `Piece::asset_path(ACTIVE_PIECE_SET)` in
  `crates/chess-core/src/pieces.rs` maps pieces to
  `assets/pieces/sahne/<color><kind>.svg`; board code does not hard-code these
  filenames.

### Fredoka variable font

- **Author / copyright:** Copyright 2016 The Fredoka Project Authors
  (<https://github.com/hafontia/Fredoka-One>).
- **Upstream collection:** Google Fonts,
  <https://github.com/google/fonts/tree/main/ofl/fredoka>
- **Version:** Fredoka 2.001 (upstream commit message
  `[gftools-packager] Fredoka: Version 2.001 added (#4345)`).
- **Pinned upstream revisions:**
  - `Fredoka[wdth,wght].ttf` at commit
    `eda3fe521878f70de0e2d91fd6d800f93f8c4758`
    (<https://github.com/google/fonts/blob/eda3fe521878f70de0e2d91fd6d800f93f8c4758/ofl/fredoka/Fredoka%5Bwdth%2Cwght%5D.ttf>);
  - `OFL.txt` at commit `bbd715dfa9aa35a1663ddcf711fc6405679c45cd`
    (<https://github.com/google/fonts/blob/bbd715dfa9aa35a1663ddcf711fc6405679c45cd/ofl/fredoka/OFL.txt>).
- **Local files:** `assets/fonts/fredoka/Fredoka-Variable.ttf` (SHA-256
  `2ba02e68b152868aef9ba28e24b3648c7d457fe6f25c761f2c2c53fb61a73fc8`),
  `assets/fonts/fredoka/OFL.txt` (verified byte-identical to the pinned
  upstream revision).
- **License:** SIL Open Font License, Version 1.1.
- **License text:** [`assets/fonts/fredoka/OFL.txt`](assets/fonts/fredoka/OFL.txt)
- **Attribution requirements:** redistributions must retain the copyright and
  license notice; the font may not be sold by itself; reserved font names and
  other OFL conditions apply. The project does not modify the font.

### Nunito variable font

- **Author / copyright:** Copyright 2014 The Nunito Project Authors
  (<https://github.com/googlefonts/nunito>).
- **Upstream collection:** Google Fonts,
  <https://github.com/google/fonts/tree/main/ofl/nunito>
- **Version:** Nunito 3.602 (upstream commit message
  `[gftools-packager] Nunito: Version 3.602 added (#4309)`).
- **Pinned upstream revisions:**
  - `Nunito[wght].ttf` at commit `604936664fd62c14271209b51f98e7f495dd1a3e`
    (<https://github.com/google/fonts/blob/604936664fd62c14271209b51f98e7f495dd1a3e/ofl/nunito/Nunito%5Bwght%5D.ttf>);
  - `OFL.txt` at commit `a5bd0ea86b2576f86672aab557a6024d272187a5`
    (<https://github.com/google/fonts/blob/a5bd0ea86b2576f86672aab557a6024d272187a5/ofl/nunito/OFL.txt>).
- **Local files:** `assets/fonts/nunito/Nunito-Variable.ttf` (SHA-256
  `bb55a5ca5c2042335b3991af27c4d0705d0ef41cac6164ac737fd8f2a1e85207`),
  `assets/fonts/nunito/OFL.txt` (verified byte-identical to the pinned
  upstream revision).
- **License:** SIL Open Font License, Version 1.1.
- **License text:** [`assets/fonts/nunito/OFL.txt`](assets/fonts/nunito/OFL.txt)
- **Attribution requirements:** redistributions must retain the copyright and
  license notice; the font may not be sold by itself; reserved font names and
  other OFL conditions apply. The project does not modify the font.

### User-provided analysis image

- **File:** `assets/Untitled.png` (517 × 609 PNG, SHA-256
  `1cfeb8bb9efc13dc734a2109b298ae2f6f623a9a8921eed13222cc380b788e56`)
- **Source:** supplied with the project brief by the project owner. It
  screenshots an analysis interface whose embedded third-party names/logos
  remain the property of their respective owners.
- **License / attribution:** ownership and licensing are unchanged by its
  inclusion. It is **not** relicensed under the project's GPL-3.0-or-later
  license and is excluded from that license grant; it is displayed uncropped as
  part of the app preview. Do not reuse it separately without permission from
  its owner.
- **Tests:** `tests/foundation_assets.rs` checks its PNG signature and
  517 × 609 dimensions; layout renders it at intrinsic aspect ratio.

### Original Caw & Check artwork

- `assets/coach/rook-crow.svg` (Rook, the crow coach) and
  `assets/brand/favicon.svg` were drawn for Caw & Check as original project
  artwork and are licensed under the project's [GNU GPL v3.0-or-later
  license](LICENSE).
- The inline UI icons in `src/components/icons.rs` are simple glyphs authored
  for this project under the same license.
- They do not reproduce Duolingo's Oscar or any other third-party character.

## Build and Verification Tools

These tools are used to build or verify the project; they are not bundled into
the app's `dist/` output.

| Tool | Version | Author / source | License | Notes |
| --- | --- | --- | --- | --- |
| Rust toolchain (`rustc`, `cargo`) | 1.100.1 verified | The Rust Project Developers; <https://github.com/rust-lang/rust> | MIT OR Apache-2.0 | Also uses the `wasm32-unknown-unknown` target |
| Trunk | 0.22.3 | Trunk contributors; <https://github.com/trunk-rs/trunk> and <https://trunkrs.dev/> | MIT | Official Windows release binary verified against SHA-256 `6ad38793f25fc47ca1c7c9722a944b0708a9faaa2207b1e51dc37d31476545ac` before installation |
| Node.js | 24.22.3 | OpenJS Foundation contributors; <https://nodejs.org/> | MIT | Development-only runtime for the Playwright harness under `tests/browser/`; not required to build or run the app and not bundled |
| `@playwright/test` | 1.66.1 | Microsoft Corporation; <https://github.com/microsoft/playwright> | Apache-2.0 | Development-only browser verification harness dependency (locked `devDependency` under `tests/browser/`); not a shipped runtime dependency |
| Microsoft Edge | 159.0.4402.78 | Microsoft; <https://www.microsoft.com/edge> | Proprietary | Installed browser channel used for verification; not required to build or run the app |

## Direct Rust Dependencies

All workspace packages declare `publish = false`. The app (`caw-and-check`)
depends on the local `caw-and-check-core` plus the direct crates `leptos` and
`console_error_panic_hook`; on `wasm32` targets it also directly depends on the
local `caw-and-check-engine-protocol` and `caw-and-check-engine-wire` crates
plus `js-sys`, `wasm-bindgen` and `web-sys` (features `ErrorEvent`,
`MessageEvent`, `Worker`, `WorkerOptions` and `WorkerType`). The app does not
depend on `caw-and-check-engine`. The pure core crate (`caw-and-check-core`)
depends on `shakmaty` and `arrayvec`; the plain data protocol crate
(`caw-and-check-engine-protocol`) depends on `serde`; and the pure baseline
engine crate (`caw-and-check-engine`) depends on `caw-and-check-core` and
`caw-and-check-engine-protocol`. The wire crate
(`caw-and-check-engine-wire`) depends on `caw-and-check-engine-protocol` and
`serde`, plus `serde-wasm-bindgen` and `wasm-bindgen` on `wasm32` targets. The
worker crate (`caw-and-check-engine-worker`) has `wasm32`-only dependencies on
`caw-and-check-engine-protocol`, `caw-and-check-engine-wire`,
`console_error_panic_hook`, `js-sys`, `wasm-bindgen` and `web-sys` (features
`DedicatedWorkerGlobalScope` and `MessageEvent`); it does not depend on
`caw-and-check-engine` yet. `serde_json` is a development-only dependency of
the protocol and engine crates.

| Crate | Version | Author | Source | License | Role |
| --- | --- | --- | --- | --- | --- |
| `leptos` | 0.8.23 (`csr` feature) | Greg Johnston | <https://github.com/leptos-rs/leptos> | MIT | Reactive UI framework compiled to WebAssembly |
| `console_error_panic_hook` | 0.1.7 | Nick Fitzgerald | <https://github.com/rustwasm/console_error_panic_hook> | Apache-2.0 OR MIT | Routes Rust panics to the browser console (app, and the engine worker on `wasm32`) |
| `shakmaty` | 0.31.0 | Niklas Fiekas (no authors declared in crate metadata) | <https://github.com/niklasf/shakmaty> | GPL-3.0-or-later | Standard chess rules, legal moves, FEN/SAN, position equality and draw detection, used only by `caw-and-check-core` |
| `arrayvec` | 0.7.9 | bluss | <https://github.com/bluss/arrayvec> | MIT OR Apache-2.0 | Fixed-capacity `MoveList` storage, used only by `caw-and-check-core` |
| `serde` | 1.0.230 (`derive` feature) | Erick Tryzelaar, David Tolnay | <https://github.com/serde-rs/serde> | MIT OR Apache-2.0 | Serialization derives for plain engine protocol types and the browser wire envelope |
| `serde_json` | 1.0.157 | No authors declared in crate metadata | <https://github.com/serde-rs/json> | MIT OR Apache-2.0 | JSON round-trip tests in the protocol/engine crates only (dev-dependency) |
| `js-sys` | 0.3.107 | The wasm-bindgen Developers | <https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/js-sys> | MIT OR Apache-2.0 | `wasm32`-only direct dependency of the app and engine worker for JavaScript globals and function bindings |
| `serde-wasm-bindgen` | 0.6.5 | Ingvar Stepanyan <me@rreverser.com> | <https://github.com/RReverser/serde-wasm-bindgen> | MIT | `wasm32`-only Rust/JavaScript codec for the wire envelope, serializing large integer types as `BigInt` |
| `wasm-bindgen` | 0.2.130 | The wasm-bindgen Developers | <https://github.com/wasm-bindgen/wasm-bindgen> | MIT OR Apache-2.0 | `wasm32`-only direct dependency of the app, wire and worker crates for Rust/JavaScript bindings |
| `web-sys` | 0.3.107 | The wasm-bindgen Developers | <https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/web-sys> | MIT OR Apache-2.0 | `wasm32`-only Web API bindings for app `Worker` creation and engine-worker `DedicatedWorkerGlobalScope`/`MessageEvent` handling |

`caw-and-check-core`, `caw-and-check-engine-protocol`, `caw-and-check-engine`,
`caw-and-check-engine-wire` and `caw-and-check-engine-worker` are original
project code under the root [GPL-3.0-or-later license](LICENSE). `shakmaty` is
used only inside that pure core crate and is not exposed to the browser or
engine crates directly; its GPL-3.0-or-later terms are compatible with the
project's license. RustyNNUE is not integrated and is not present in the
dependency graph or repository.

## Transitive Rust Dependencies

`Cargo.lock` pins **192 third-party Rust packages** (including build and
platform-specific dependencies) across the workspace graph. The inventory below
is generated from `cargo metadata --format-version 1 --locked` and was last
updated for the Engine Browser Gates 1–2; it grew from 180 packages at the
foundation milestone to 191 at Rules & History with `shakmaty`, `arrayvec`,
`autocfg`, `bincode`, `bincode_derive`, `bitflags`, `btoi`, `nohash-hasher`,
`num-traits`, `unty` and `virtue`. Engine Core added only the local workspace
crates `caw-and-check-engine` and `caw-and-check-engine-protocol` and made
`arrayvec`, `serde` and `serde_json` direct dependencies, so the third-party
count remained **191** and no third-party table rows changed. Engine Browser
Gates 1–2 added the local `caw-and-check-engine-wire` and
`caw-and-check-engine-worker` crates and made `js-sys`, `wasm-bindgen`,
`web-sys` and `serde-wasm-bindgen` direct (target-specific) dependencies; only
`serde-wasm-bindgen 0.6.5` is new to the registry inventory, bringing the count
to **192**. Versions, licenses, authors where declared in crate metadata, and
repository URLs are recorded per package. Where a crate does not declare
authors, the table says so; consult its repository for copyright holders and any
NOTICE file.

**Attribution and redistribution requirements for Rust crates:**

- Preserve the copyright and permission notices of each crate when
  redistributing source or compiled forms. MIT, Apache-2.0, BSD-style and
  Unlicense/MIT crates require their notices to travel with distributions;
  Apache-2.0 additionally requires preserving any `NOTICE` file supplied by the
  crate and stating significant changes if modified.
- Unicode-3.0 crates (ICU4X and related Unicode data) require preserving the
  Unicode copyright and license notice.
- Zlib-licensed crates require preserving the notice and must not be
  misrepresented as original work.
- BSL-1.0 (`xxhash-rust`), CC0-1.0 (`base16`) and other permissive licenses
  apply their own short notice conditions; see each crate's source.
- This file and `LICENSE` must remain available with any release that
  redistributes these crates or their compiled output. Full license texts are
  shipped in the crate sources fetched by Cargo and linked from each crate's
  repository.

**How to update:** when `Cargo.lock` changes, regenerate the table from
`cargo metadata --format-version 1 --locked` and update the package count,
versions, authors, repositories and licenses. Do not drop entries for crates
that remain in the lockfile.

<!-- BEGIN GENERATED RUST DEPENDENCY INVENTORY -->

| Crate | Version | License | Author(s) | Source |
| --- | --- | --- | --- | --- |
| `aho-corasick` | 1.1.5 | Unlicense OR MIT | `Andrew Gallant <jamslam@gmail.com>` | <https://github.com/BurntSushi/aho-corasick> |
| `any_spawner` | 0.3.0 | MIT | `Greg Johnston` | <https://github.com/leptos-rs/leptos> |
| `anyhow` | 1.0.105 | MIT OR Apache-2.0 | `David Tolnay <dtolnay@gmail.com>` | <https://github.com/dtolnay/anyhow> |
| `arrayvec` | 0.7.9 | MIT OR Apache-2.0 | `bluss` | <https://github.com/bluss/arrayvec> |
| `async-lock` | 3.5.0 | Apache-2.0 OR MIT | `Stjepan Glavina <stjepang@gmail.com>` | <https://github.com/smol-rs/async-lock> |
| `async-once-cell` | 0.5.4 | MIT OR Apache-2.0 | `Daniel De Graaf <code@danieldg.net>` | <https://github.com/danieldg/async-once-cell> |
| `async-trait` | 0.1.92 | MIT OR Apache-2.0 | `David Tolnay <dtolnay@gmail.com>` | <https://github.com/dtolnay/async-trait> |
| `attribute-derive` | 0.11.0 | MIT OR Apache-2.0 | `Not declared in crate metadata` | <https://github.com/ModProg/attribute-derive> |
| `attribute-derive-macro` | 0.11.0 | MIT | `Not declared in crate metadata` | <https://github.com/ModProg/attribute-derive> |
| `autocfg` | 1.5.2 | Apache-2.0 OR MIT | `Josh Stone <cuviper@gmail.com>` | <https://github.com/cuviper/autocfg> |
| `base16` | 0.2.1 | CC0-1.0 | `Thom Chiovoloni <tchiovoloni@mozilla.com>` | <https://github.com/thomcc/rust-base16> |
| `base64` | 0.22.1 | MIT OR Apache-2.0 | `Marshall Pierce <marshall@mpierce.org>` | <https://github.com/marshallpierce/rust-base64> |
| `bincode` | 2.0.1 | MIT | `Ty Overby <ty@pre-alpha.com>; Zoey Riordan <zoey@dos.cafe>; Victor Koenders <bincode@trangar.com>` | <https://github.com/bincode-org/bincode> |
| `bincode_derive` | 2.0.1 | MIT | `Zoey Riordan <zoey@dos.cafe>; Victor Koenders <bincode@trangar.com>` | <https://github.com/bincode-org/bincode> |
| `bitflags` | 2.13.3 | MIT OR Apache-2.0 | `Not declared in crate metadata` | <https://github.com/bitflags/bitflags> |
| `block-buffer` | 0.10.4 | MIT OR Apache-2.0 | `RustCrypto Developers` | <https://github.com/RustCrypto/utils> |
| `btoi` | 0.5.0 | MIT OR Apache-2.0 | `Niklas Fiekas <niklas.fiekas@backscattering.de>` | <https://github.com/niklasf/rust-btoi> |
| `bumpalo` | 3.20.4 | MIT OR Apache-2.0 | `Nick Fitzgerald <fitzgen@gmail.com>` | <https://github.com/fitzgen/bumpalo> |
| `bytes` | 1.12.2 | MIT | `Carl Lerche <me@carllerche.com>; Sean McArthur <sean@seanmonstar.com>` | <https://github.com/tokio-rs/bytes> |
| `camino` | 1.2.6 | MIT OR Apache-2.0 | `Without Boats <saoirse@without.boats>; Ashley Williams <ashley666ashley@gmail.com>; Steve Klabnik <steve@steveklabnik.com>; Rain <rain@sunshowers.io>` | <https://github.com/camino-rs/camino> |
| `cfg-if` | 1.0.5 | MIT OR Apache-2.0 | `Alex Crichton <alex@alexcrichton.com>` | <https://github.com/rust-lang/cfg-if> |
| `codee` | 0.3.5 | MIT OR Apache-2.0 | `Not declared in crate metadata` | <https://github.com/Synphonyte/codee> |
| `collection_literals` | 1.0.3 | MIT | `Not declared in crate metadata` | <https://github.com/staedoix/collection_literals> |
| `config` | 0.15.27 | MIT OR Apache-2.0 | `Not declared in crate metadata` | <https://github.com/rust-cli/config-rs> |
| `console_error_panic_hook` | 0.1.7 | Apache-2.0/MIT | `Nick Fitzgerald <fitzgen@gmail.com>` | <https://github.com/rustwasm/console_error_panic_hook> |
| `const-str` | 1.1.0 | MIT | `Nugine <nugine@foxmail.com>` | <https://github.com/Nugine/const-str> |
| `const_format` | 0.2.37 | Zlib | `rodrimati1992 <rodrimatt1985@gmail.com>` | <https://github.com/rodrimati1992/const_format_crates/> |
| `const_format_proc_macros` | 0.2.37 | Zlib | `rodrimati1992 <rodrimatt1985@gmail.com>` | <https://github.com/rodrimati1992/const_format_crates/> |
| `const_str_slice_concat` | 0.1.0 | MIT | `Greg Johnston` | <https://github.com/leptos-rs/leptos> |
| `convert_case` | 0.11.0 | MIT | `rutrum <dave@rutrum.net>` | <https://github.com/rutrum/convert-case> |
| `convert_case` | 0.6.0 | MIT | `Rutrum <dave@rutrum.net>` | <https://github.com/rutrum/convert-case> |
| `convert_case_extras` | 0.2.0 | MIT | `rutrum <dave@rutrum.net>` | <https://github.com/rutrum/convert-case-extras> |
| `cpufeatures` | 0.2.17 | MIT OR Apache-2.0 | `RustCrypto Developers` | <https://github.com/RustCrypto/utils> |
| `crypto-common` | 0.1.7 | MIT OR Apache-2.0 | `RustCrypto Developers` | <https://github.com/RustCrypto/traits> |
| `derive-where` | 1.7.0 | MIT OR Apache-2.0 | `Not declared in crate metadata` | <https://github.com/ModProg/derive-where> |
| `digest` | 0.10.7 | MIT OR Apache-2.0 | `RustCrypto Developers` | <https://github.com/RustCrypto/traits> |
| `displaydoc` | 0.2.7 | MIT OR Apache-2.0 | `Jane Lusby <jlusby@yaah.dev>` | <https://github.com/yaahc/displaydoc> |
| `drain_filter_polyfill` | 0.1.3 | MIT OR Apache-2.0 | `Not declared in crate metadata` | <https://github.com/whentze/drain_filter_polyfill.git> |
| `either` | 1.19.0 | MIT OR Apache-2.0 | `Not declared in crate metadata` | <https://github.com/rayon-rs/either> |
| `either_of` | 0.1.9 | MIT | `Greg Johnston` | <https://github.com/leptos-rs/leptos> |
| `equivalent` | 1.0.3 | Apache-2.0 OR MIT | `Not declared in crate metadata` | <https://github.com/indexmap-rs/equivalent> |
| `erased` | 0.1.2 | MIT | `Jonathan Brouwer <jonathantbrouwer@gmail.com>; Jonathan Dönszelmann <jonabent@gmail.com>` | <https://github.com/JonathanBrouwer/erased> |
| `event-listener` | 5.4.2 | Apache-2.0 OR MIT | `Stjepan Glavina <stjepang@gmail.com>; John Nunley <dev@notgull.net>` | <https://github.com/smol-rs/event-listener> |
| `event-listener-strategy` | 0.5.4 | Apache-2.0 OR MIT | `John Nunley <dev@notgull.net>` | <https://github.com/smol-rs/event-listener-strategy> |
| `form_urlencoded` | 1.2.3 | MIT OR Apache-2.0 | `The rust-url developers` | <https://github.com/servo/rust-url> |
| `futures` | 0.3.34 | MIT OR Apache-2.0 | `Not declared in crate metadata` | <https://github.com/rust-lang/futures-rs> |
| `futures-channel` | 0.3.34 | MIT OR Apache-2.0 | `Not declared in crate metadata` | <https://github.com/rust-lang/futures-rs> |
| `futures-core` | 0.3.34 | MIT OR Apache-2.0 | `Not declared in crate metadata` | <https://github.com/rust-lang/futures-rs> |
| `futures-executor` | 0.3.34 | MIT OR Apache-2.0 | `Not declared in crate metadata` | <https://github.com/rust-lang/futures-rs> |
| `futures-io` | 0.3.34 | MIT OR Apache-2.0 | `Not declared in crate metadata` | <https://github.com/rust-lang/futures-rs> |
| `futures-macro` | 0.3.34 | MIT OR Apache-2.0 | `Not declared in crate metadata` | <https://github.com/rust-lang/futures-rs> |
| `futures-sink` | 0.3.34 | MIT OR Apache-2.0 | `Not declared in crate metadata` | <https://github.com/rust-lang/futures-rs> |
| `futures-task` | 0.3.34 | MIT OR Apache-2.0 | `Not declared in crate metadata` | <https://github.com/rust-lang/futures-rs> |
| `futures-util` | 0.3.34 | MIT OR Apache-2.0 | `Not declared in crate metadata` | <https://github.com/rust-lang/futures-rs> |
| `generic-array` | 0.14.7 | MIT | `Bartłomiej Kamiński <fizyk20@gmail.com>; Aaron Trent <novacrazy@gmail.com>` | <https://github.com/fizyk20/generic-array.git> |
| `getrandom` | 0.4.4 | MIT OR Apache-2.0 | `The Rand Project Developers` | <https://github.com/rust-random/getrandom> |
| `gloo-net` | 0.6.0 | MIT OR Apache-2.0 | `Rust and WebAssembly Working Group; Elina <imelina@elina.website>` | <https://github.com/rustwasm/gloo> |
| `gloo-utils` | 0.2.0 | MIT OR Apache-2.0 | `Rust and WebAssembly Working Group` | <https://github.com/rustwasm/gloo/tree/master/crates/utils> |
| `guardian` | 1.3.0 | MIT OR Apache-2.0 | `Jon Gjengset <jon@thesquareplanet.com>` | <https://github.com/jonhoo/guardian.git> |
| `hashbrown` | 0.17.2 | MIT OR Apache-2.0 | `Not declared in crate metadata` | <https://github.com/rust-lang/hashbrown> |
| `html-escape` | 0.2.15 | MIT | `Magic Len <len@magiclen.org>` | <https://github.com/magiclen/html-escape> |
| `http` | 1.6.0 | MIT OR Apache-2.0 | `Alex Crichton <alex@alexcrichton.com>; Carl Lerche <me@carllerche.com>; Sean McArthur <sean@seanmonstar.com>` | <https://github.com/hyperium/http> |
| `hydration_context` | 0.3.2 | MIT | `Greg Johnston` | <https://github.com/leptos-rs/leptos> |
| `icu_collections` | 2.4.0 | Unicode-3.0 | `The ICU4X Project Developers` | <https://github.com/unicode-org/icu4x> |
| `icu_locale_core` | 2.4.0 | Unicode-3.0 | `The ICU4X Project Developers` | <https://github.com/unicode-org/icu4x> |
| `icu_normalizer` | 2.4.0 | Unicode-3.0 | `The ICU4X Project Developers` | <https://github.com/unicode-org/icu4x> |
| `icu_normalizer_data` | 2.4.0 | Unicode-3.0 | `The ICU4X Project Developers` | <https://github.com/unicode-org/icu4x> |
| `icu_properties` | 2.4.0 | Unicode-3.0 | `The ICU4X Project Developers` | <https://github.com/unicode-org/icu4x> |
| `icu_properties_data` | 2.4.0 | Unicode-3.0 | `The ICU4X Project Developers` | <https://github.com/unicode-org/icu4x> |
| `icu_provider` | 2.4.0 | Unicode-3.0 | `The ICU4X Project Developers` | <https://github.com/unicode-org/icu4x> |
| `idna` | 1.1.0 | MIT OR Apache-2.0 | `The rust-url developers` | <https://github.com/servo/rust-url/> |
| `idna_adapter` | 1.2.2 | Apache-2.0 OR MIT | `The rust-url developers` | <https://github.com/hsivonen/idna_adapter> |
| `indexmap` | 2.15.0 | Apache-2.0 OR MIT | `Not declared in crate metadata` | <https://github.com/indexmap-rs/indexmap> |
| `interpolator` | 0.5.0 | MIT OR Apache-2.0 | `Not declared in crate metadata` | <https://github.com/ModProg/interpolator> |
| `itertools` | 0.14.0 | MIT OR Apache-2.0 | `bluss` | <https://github.com/rust-itertools/itertools> |
| `itoa` | 1.0.19 | MIT OR Apache-2.0 | `David Tolnay <dtolnay@gmail.com>` | <https://github.com/dtolnay/itoa> |
| `js-sys` | 0.3.107 | MIT OR Apache-2.0 | `The wasm-bindgen Developers` | <https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/js-sys> |
| `konst` | 0.2.20 | Zlib | `rodrimati1992 <rodrimatt1985@gmail.com>` | <https://github.com/rodrimati1992/konst/> |
| `konst_macro_rules` | 0.2.19 | Zlib | `rodrimati1992 <rodrimatt1985@gmail.com>` | <https://github.com/rodrimati1992/konst/> |
| `leptos` | 0.8.23 | MIT | `Greg Johnston` | <https://github.com/leptos-rs/leptos> |
| `leptos_config` | 0.8.10 | MIT | `Greg Johnston` | <https://github.com/leptos-rs/leptos> |
| `leptos_dom` | 0.8.8 | MIT | `Greg Johnston` | <https://github.com/leptos-rs/leptos> |
| `leptos_hot_reload` | 0.8.7 | MIT | `Greg Johnston` | <https://github.com/leptos-rs/leptos> |
| `leptos_macro` | 0.8.20 | MIT | `Greg Johnston` | <https://github.com/leptos-rs/leptos> |
| `leptos_server` | 0.8.8 | MIT | `Greg Johnston` | <https://github.com/leptos-rs/leptos> |
| `libc` | 0.2.192 | MIT OR Apache-2.0 | `Not declared in crate metadata` | <https://github.com/rust-lang/libc> |
| `litemap` | 0.8.3 | Unicode-3.0 | `The ICU4X Project Developers` | <https://github.com/unicode-org/icu4x> |
| `manyhow` | 0.14.1 | MIT OR Apache-2.0 | `Not declared in crate metadata` | <https://github.com/ModProg/manyhow> |
| `manyhow-macros` | 0.14.1 | MIT OR Apache-2.0 | `Not declared in crate metadata` | <https://github.com/ModProg/manyhow> |
| `memchr` | 2.8.4 | Unlicense OR MIT | `Andrew Gallant <jamslam@gmail.com>; bluss` | <https://github.com/BurntSushi/memchr> |
| `next_tuple` | 0.1.0 | MIT | `Greg Johnston` | <https://github.com/leptos-rs/leptos> |
| `nohash-hasher` | 0.2.0 | Apache-2.0 OR MIT | `Parity Technologies <admin@parity.io>` | <https://github.com/paritytech/nohash-hasher> |
| `num-traits` | 0.2.19 | MIT OR Apache-2.0 | `The Rust Project Developers` | <https://github.com/rust-num/num-traits> |
| `oco_ref` | 0.2.1 | MIT | `Danik Vitek; Greg Johnston` | <https://github.com/leptos-rs/leptos> |
| `or_poisoned` | 0.1.0 | MIT | `Greg Johnston` | <https://github.com/leptos-rs/leptos> |
| `parking` | 2.2.1 | Apache-2.0 OR MIT | `Stjepan Glavina <stjepang@gmail.com>; The Rust Project Developers` | <https://github.com/smol-rs/parking> |
| `paste` | 1.0.15 | MIT OR Apache-2.0 | `David Tolnay <dtolnay@gmail.com>` | <https://github.com/dtolnay/paste> |
| `pathdiff` | 0.2.3 | MIT/Apache-2.0 | `Manish Goregaokar <manishsmail@gmail.com>` | <https://github.com/Manishearth/pathdiff> |
| `percent-encoding` | 2.3.2 | MIT OR Apache-2.0 | `The rust-url developers` | <https://github.com/servo/rust-url/> |
| `pin-project` | 1.2.0 | Apache-2.0 OR MIT | `Not declared in crate metadata` | <https://github.com/taiki-e/pin-project> |
| `pin-project-internal` | 1.2.0 | Apache-2.0 OR MIT | `Not declared in crate metadata` | <https://github.com/taiki-e/pin-project> |
| `pin-project-lite` | 0.2.19 | Apache-2.0 OR MIT | `Not declared in crate metadata` | <https://github.com/taiki-e/pin-project-lite> |
| `potential_utf` | 0.1.6 | Unicode-3.0 | `The ICU4X Project Developers` | <https://github.com/unicode-org/icu4x> |
| `prettyplease` | 0.3.0 | MIT OR Apache-2.0 | `David Tolnay <dtolnay@gmail.com>` | <https://github.com/dtolnay/prettyplease> |
| `proc-macro-utils` | 0.10.0 | MIT OR Apache-2.0 | `Not declared in crate metadata` | <https://github.com/ModProg/proc-macro-utils> |
| `proc-macro2` | 1.0.107 | MIT OR Apache-2.0 | `David Tolnay <dtolnay@gmail.com>; Alex Crichton <alex@alexcrichton.com>` | <https://github.com/dtolnay/proc-macro2> |
| `proc-macro2-diagnostics` | 0.11.0 | MIT/Apache-2.0 | `Sergio Benitez <sb@sergio.bz>` | <https://github.com/SergioBenitez/proc-macro2-diagnostics> |
| `quote` | 1.0.47 | MIT OR Apache-2.0 | `David Tolnay <dtolnay@gmail.com>` | <https://github.com/dtolnay/quote> |
| `quote-use` | 0.9.0 | MIT | `Not declared in crate metadata` | <https://github.com/ModProg/quote-use> |
| `quote-use-macros` | 0.9.0 | MIT | `Not declared in crate metadata` | <https://github.com/ModProg/quote-use> |
| `r-efi` | 7.2.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later | `Not declared in crate metadata` | <https://github.com/r-efi/r-efi> |
| `reactive_graph` | 0.2.16 | MIT | `Greg Johnston` | <https://github.com/leptos-rs/leptos> |
| `reactive_stores` | 0.4.4 | MIT | `Greg Johnston` | <https://github.com/leptos-rs/leptos> |
| `reactive_stores_macro` | 0.4.4 | MIT | `Greg Johnston` | <https://github.com/leptos-rs/leptos> |
| `regex` | 1.13.2 | MIT OR Apache-2.0 | `The Rust Project Developers; Andrew Gallant <jamslam@gmail.com>` | <https://github.com/rust-lang/regex> |
| `regex-automata` | 0.4.19 | MIT OR Apache-2.0 | `The Rust Project Developers; Andrew Gallant <jamslam@gmail.com>` | <https://github.com/rust-lang/regex> |
| `regex-syntax` | 0.8.12 | MIT OR Apache-2.0 | `The Rust Project Developers; Andrew Gallant <jamslam@gmail.com>` | <https://github.com/rust-lang/regex> |
| `rstml` | 0.13.1 | MIT | `vldm <me@vldm.cc>; stoically <stoically@protonmail.com>` | <https://github.com/rs-tml/rstml> |
| `rustc-hash` | 2.1.5 | Apache-2.0 OR MIT | `The Rust Project Developers` | <https://github.com/rust-lang/rustc-hash> |
| `rustc_version` | 0.4.1 | MIT OR Apache-2.0 | `Not declared in crate metadata` | <https://github.com/djc/rustc-version-rs> |
| `rustversion` | 1.0.23 | MIT OR Apache-2.0 | `David Tolnay <dtolnay@gmail.com>` | <https://github.com/dtolnay/rustversion> |
| `same-file` | 1.0.6 | Unlicense/MIT | `Andrew Gallant <jamslam@gmail.com>` | <https://github.com/BurntSushi/same-file> |
| `semver` | 1.0.28 | MIT OR Apache-2.0 | `David Tolnay <dtolnay@gmail.com>` | <https://github.com/dtolnay/semver> |
| `send_wrapper` | 0.6.0 | MIT/Apache-2.0 | `Thomas Keh` | <https://github.com/thk1/send_wrapper> |
| `serde` | 1.0.230 | MIT OR Apache-2.0 | `Erick Tryzelaar <erick.tryzelaar@gmail.com>; David Tolnay <dtolnay@gmail.com>` | <https://github.com/serde-rs/serde> |
| `serde-wasm-bindgen` | 0.6.5 | MIT | `Ingvar Stepanyan <me@rreverser.com>` | <https://github.com/RReverser/serde-wasm-bindgen> |
| `serde_core` | 1.0.230 | MIT OR Apache-2.0 | `Erick Tryzelaar <erick.tryzelaar@gmail.com>; David Tolnay <dtolnay@gmail.com>` | <https://github.com/serde-rs/serde> |
| `serde_derive` | 1.0.230 | MIT OR Apache-2.0 | `Erick Tryzelaar <erick.tryzelaar@gmail.com>; David Tolnay <dtolnay@gmail.com>` | <https://github.com/serde-rs/serde> |
| `serde_json` | 1.0.157 | MIT OR Apache-2.0 | `Not declared in crate metadata` | <https://github.com/serde-rs/json> |
| `serde_qs` | 0.15.0 | MIT/Apache-2.0 | `Sam Scott <sam@osohq.com>` | <https://github.com/samscott89/serde_qs> |
| `serde_spanned` | 1.1.3 | MIT OR Apache-2.0 | `Not declared in crate metadata` | <https://github.com/toml-rs/toml> |
| `server_fn` | 0.8.13 | MIT | `Greg Johnston; Ben Wishovich` | <https://github.com/leptos-rs/leptos> |
| `server_fn_macro` | 0.8.12 | MIT | `Greg Johnston` | <https://github.com/leptos-rs/leptos> |
| `server_fn_macro_default` | 0.8.6 | MIT | `Greg Johnston` | <https://github.com/leptos-rs/leptos> |
| `sha2` | 0.10.9 | MIT OR Apache-2.0 | `RustCrypto Developers` | <https://github.com/RustCrypto/hashes> |
| `shakmaty` | 0.31.0 | GPL-3.0-or-later | `Not declared in crate metadata` | <https://github.com/niklasf/shakmaty> |
| `slab` | 0.4.12 | MIT | `Carl Lerche <me@carllerche.com>` | <https://github.com/tokio-rs/slab> |
| `slotmap` | 1.1.1 | Zlib | `Orson Peters <orsonpeters@gmail.com>` | <https://github.com/orlp/slotmap> |
| `smallvec` | 1.16.7 | MIT OR Apache-2.0 | `The Servo Project Developers` | <https://github.com/smallvec/smallvec> |
| `stable_deref_trait` | 1.2.1 | MIT OR Apache-2.0 | `Robert Grosse <n210241048576@gmail.com>` | <https://github.com/storyyeller/stable_deref_trait> |
| `syn` | 2.0.119 | MIT OR Apache-2.0 | `David Tolnay <dtolnay@gmail.com>` | <https://github.com/dtolnay/syn> |
| `syn` | 3.0.10 | MIT OR Apache-2.0 | `David Tolnay <dtolnay@gmail.com>` | <https://github.com/dtolnay/syn> |
| `synstructure` | 0.14.0 | MIT | `Nika Layzell <nika@thelayzells.com>` | <https://github.com/mystor/synstructure> |
| `tachys` | 0.2.19 | MIT | `Greg Johnston` | <https://github.com/leptos-rs/leptos> |
| `thiserror` | 1.0.69 | MIT OR Apache-2.0 | `David Tolnay <dtolnay@gmail.com>` | <https://github.com/dtolnay/thiserror> |
| `thiserror` | 2.0.21 | MIT OR Apache-2.0 | `David Tolnay <dtolnay@gmail.com>` | <https://github.com/dtolnay/thiserror> |
| `thiserror-impl` | 1.0.69 | MIT OR Apache-2.0 | `David Tolnay <dtolnay@gmail.com>` | <https://github.com/dtolnay/thiserror> |
| `thiserror-impl` | 2.0.21 | MIT OR Apache-2.0 | `David Tolnay <dtolnay@gmail.com>` | <https://github.com/dtolnay/thiserror> |
| `throw_error` | 0.3.1 | MIT | `Greg Johnston` | <https://github.com/leptos-rs/leptos> |
| `tinystr` | 0.8.5 | Unicode-3.0 | `The ICU4X Project Developers` | <https://github.com/unicode-org/icu4x> |
| `tokio` | 1.55.0 | MIT | `Tokio Contributors <team@tokio.rs>` | <https://github.com/tokio-rs/tokio> |
| `toml` | 1.2.3+spec-1.1.0 | MIT OR Apache-2.0 | `Not declared in crate metadata` | <https://github.com/toml-rs/toml> |
| `toml_datetime` | 1.1.3+spec-1.1.0 | MIT OR Apache-2.0 | `Not declared in crate metadata` | <https://github.com/toml-rs/toml> |
| `toml_parser` | 1.1.7+spec-1.1.0 | MIT OR Apache-2.0 | `Not declared in crate metadata` | <https://github.com/toml-rs/toml> |
| `toml_writer` | 1.2.0+spec-1.1.0 | MIT OR Apache-2.0 | `Not declared in crate metadata` | <https://github.com/toml-rs/toml> |
| `typed-builder` | 0.23.2 | MIT OR Apache-2.0 | `IdanArye <idanarye@gmail.com>; Chris Morgan <me@chrismorgan.info>` | <https://github.com/idanarye/rust-typed-builder> |
| `typed-builder-macro` | 0.23.2 | MIT OR Apache-2.0 | `IdanArye <idanarye@gmail.com>; Chris Morgan <me@chrismorgan.info>` | <https://github.com/idanarye/rust-typed-builder> |
| `typenum` | 1.20.1 | MIT OR Apache-2.0 | `Not declared in crate metadata` | <https://github.com/paholg/typenum> |
| `unicode-ident` | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 | `David Tolnay <dtolnay@gmail.com>` | <https://github.com/dtolnay/unicode-ident> |
| `unicode-segmentation` | 1.14.0 | MIT OR Apache-2.0 | `kwantam <kwantam@gmail.com>; Manish Goregaokar <manishsmail@gmail.com>` | <https://github.com/unicode-rs/unicode-segmentation> |
| `unicode-xid` | 0.2.6 | MIT OR Apache-2.0 | `erick.tryzelaar <erick.tryzelaar@gmail.com>; kwantam <kwantam@gmail.com>; Manish Goregaokar <manishsmail@gmail.com>` | <https://github.com/unicode-rs/unicode-xid> |
| `unty` | 0.0.4 | MIT OR Apache-2.0 | `Victor Koenders <bincode@trang.ar>` | <https://github.com/bincode-org/unty> |
| `url` | 2.5.9 | MIT OR Apache-2.0 | `The rust-url developers` | <https://github.com/servo/rust-url> |
| `utf8_iter` | 1.1.0 | Apache-2.0 OR MIT | `Henri Sivonen <hsivonen@hsivonen.fi>` | <https://github.com/hsivonen/utf8_iter> |
| `utf_types` | 1.0.0 | Apache-2.0 OR MIT | `Henri Sivonen <hsivonen@hsivonen.fi>` | <https://github.com/hsivonen/utf_types> |
| `uuid` | 1.29.3 | Apache-2.0 OR MIT | `Not declared in crate metadata` | <https://github.com/uuid-rs/uuid> |
| `version_check` | 0.9.5 | MIT/Apache-2.0 | `Sergio Benitez <sb@sergio.bz>` | <https://github.com/SergioBenitez/version_check> |
| `virtue` | 0.0.18 | MIT | `Not declared in crate metadata` | <https://github.com/bincode-org/virtue> |
| `walkdir` | 2.5.1 | Unlicense/MIT | `Andrew Gallant <jamslam@gmail.com>` | <https://github.com/BurntSushi/walkdir> |
| `wasm-bindgen` | 0.2.130 | MIT OR Apache-2.0 | `The wasm-bindgen Developers` | <https://github.com/wasm-bindgen/wasm-bindgen> |
| `wasm-bindgen-futures` | 0.4.80 | MIT OR Apache-2.0 | `The wasm-bindgen Developers` | <https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/futures> |
| `wasm-bindgen-macro` | 0.2.130 | MIT OR Apache-2.0 | `The wasm-bindgen Developers` | <https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/macro> |
| `wasm-bindgen-macro-support` | 0.2.130 | MIT OR Apache-2.0 | `The wasm-bindgen Developers` | <https://github.com/wasm-bindgen/wasm-bindgen/tree/main/crates/macro-support> |
| `wasm-bindgen-shared` | 0.2.130 | MIT OR Apache-2.0 | `The wasm-bindgen Developers` | <https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/shared> |
| `wasm-streams` | 0.5.0 | MIT OR Apache-2.0 | `Mattias Buelens <mattias@buelens.com>` | <https://github.com/MattiasBuelens/wasm-streams/> |
| `wasm_split_helpers` | 0.2.3 | MIT OR Apache-2.0 | `Greg Johnston <greg.johnston@gmail.com>; Jeremy Maitin-Shepard <jbms@google.com>; Martin Molzer <worldsbegin@gmx.de>` | <https://github.com/WorldSEnder/wasm-split-prototype> |
| `wasm_split_macros` | 0.2.2 | MIT OR Apache-2.0 | `Greg Johnston <greg.johnston@gmail.com>; Jeremy Maitin-Shepard <jbms@google.com>; Martin Molzer <worldsbegin@gmx.de>` | <https://github.com/WorldSEnder/wasm-split-prototype> |
| `web-sys` | 0.3.107 | MIT OR Apache-2.0 | `The wasm-bindgen Developers` | <https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/web-sys> |
| `winapi-util` | 0.1.11 | Unlicense OR MIT | `Andrew Gallant <jamslam@gmail.com>` | <https://github.com/BurntSushi/winapi-util> |
| `windows-link` | 0.2.1 | MIT OR Apache-2.0 | `Not declared in crate metadata` | <https://github.com/microsoft/windows-rs> |
| `windows-sys` | 0.61.2 | MIT OR Apache-2.0 | `Not declared in crate metadata` | <https://github.com/microsoft/windows-rs> |
| `winnow` | 1.0.5 | MIT | `Not declared in crate metadata` | <https://github.com/winnow-rs/winnow> |
| `writeable` | 0.6.4 | Unicode-3.0 | `The ICU4X Project Developers` | <https://github.com/unicode-org/icu4x> |
| `xxhash-rust` | 0.8.21 | BSL-1.0 | `Douman <douman@gmx.se>` | <https://github.com/DoumanAsh/xxhash-rust> |
| `yoke` | 0.8.4 | Unicode-3.0 | `Manish Goregaokar <manishsmail@gmail.com>` | <https://github.com/unicode-org/icu4x> |
| `yoke-derive` | 0.8.4 | Unicode-3.0 | `Manish Goregaokar <manishsmail@gmail.com>` | <https://github.com/unicode-org/icu4x> |
| `zerofrom` | 0.1.8 | Unicode-3.0 | `The ICU4X Project Developers` | <https://github.com/unicode-org/icu4x> |
| `zerofrom-derive` | 0.1.8 | Unicode-3.0 | `Manish Goregaokar <manishsmail@gmail.com>` | <https://github.com/unicode-org/icu4x> |
| `zerotrie` | 0.2.5 | Unicode-3.0 | `The ICU4X Project Developers` | <https://github.com/unicode-org/icu4x> |
| `zerovec` | 0.11.9 | Unicode-3.0 | `The ICU4X Project Developers` | <https://github.com/unicode-org/icu4x> |
| `zerovec-derive` | 0.11.7 | Unicode-3.0 | `Manish Goregaokar <manishsmail@gmail.com>` | <https://github.com/unicode-org/icu4x> |
| `zmij` | 1.0.23 | MIT | `David Tolnay <dtolnay@gmail.com>` | <https://github.com/dtolnay/zmij> |
<!-- END GENERATED RUST DEPENDENCY INVENTORY -->
