# Contributing to Caw & Check

Thanks for helping Caw & Check become a better chess learning game. This guide
covers the development environment, project conventions, testing expectations
and contribution workflow.

The project is currently at its **Rules & History milestone**: a two-sided
local practice board with legal moves, draw rules, real move history and
read-only review. Bots, lessons, coach dialogue, progression and persistence are
not implemented yet. Please keep proposals scoped to the current milestone
unless an issue or maintainer discussion says otherwise. See
[`docs/ROADMAP.md`](docs/ROADMAP.md).

## Development Setup

### Prerequisites

- Git
- Rust 1.100.1 (verified) or a compatible toolchain; edition 2024 requires
  Rust 1.85+.
- Trunk 0.22.3
- A modern browser for manual verification

Set up the toolchain and target:

```powershell
rustup target add wasm32-unknown-unknown
```

Install Trunk either from the [v0.22.3 release](https://github.com/trunk-rs/trunk/releases/tag/v0.22.3)
or with Cargo:

```powershell
cargo install trunk --locked --version 0.22.3
```

Verify the tools:

```powershell
rustc --version
cargo --version
trunk --version
```

### Local Workflow

From the repository root:

```powershell
trunk serve
```

Open <http://127.0.0.1:8080>. Trunk rebuilds the WebAssembly bundle and assets
when watched files change. There is no Node.js build step, backend or `.env`
file for the application.

## Project Conventions

### Rust and Leptos

- Keep pure chess/domain logic in `crates/chess-core` with no Leptos, DOM or
  browser dependencies. UI components in `src/` should depend on that crate,
  never the reverse.
- `shakmaty` is a dependency of `caw-and-check-core` only. Do not expose
  Shakmaty types to the browser crate or add a direct `shakmaty` dependency to
  the root package; wrap rules, FEN/SAN and draw behavior in core types.
- Keep live game state authoritative and separate from the review cursor.
  Browsing history must never mutate the live game, and takebacks must truncate
  live history and mark the game as unrated practice.
- Keep rendering components small and named by responsibility, following the
  existing modules under `src/components/`.
- Use Rust documentation comments (`///` for items, `//!` for modules) for
  public APIs and for non-obvious decisions. Add or update module docs when
  adding modules.
- Run `cargo fmt --all` before committing. Keep code warning-free under
  `cargo clippy --workspace --all-targets -- -D warnings`.
- Avoid panics in browser paths. `console_error_panic_hook` reports panics to
  the console, but a panic still breaks the UI. Use `Result`/`Option` handling
  in application logic; tests may use `expect`/`unwrap` where a failure message
  is useful.
- Do not introduce a backend, network call or runtime third-party request
  without an accepted architectural decision. v1 is client-only.
- No feature may claim to be implemented in UI copy or documentation before it
  works. Preview-only content must be clearly labelled.

### CSS and Accessibility

- Style with the design tokens in `styles/main.css` (`--ink`, `--teal`,
  `--gold`, `--coral`, font stacks, shadows, radii). Avoid one-off colours when
  an existing token applies.
- Preserve responsive behaviour down to 320 px and test at desktop, tablet and
  mobile widths.
- Keep semantic landmarks, labelled controls, visible focus styles, the skip
  link and `prefers-reduced-motion` handling intact.
- Do not add remote font, image or stylesheet URLs. All runtime assets must be
  local and copied by Trunk.

### Assets and Licensing

- Never hotlink third-party assets at runtime.
- Chess pieces use the vendored Sahne SVGs through `Piece::asset_path` and
  `PieceSet`; do not hard-code piece filenames in board components and do not
  substitute Unicode characters or custom-drawn pieces.
- Any new third-party asset must include its source URL, author, version or
  commit, license text and any attribution requirements. Put license files
  beside the asset and update [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md).
- Only add assets whose license is compatible with the GPL-3.0-or-later project
  and whose terms are respected. Do not copy artwork or characters from other
  products.
- `assets/Untitled.png` is a user-supplied image and is excluded from the
  project's GPL-3.0-or-later license; do not assume it can be reused separately.

## Testing Requirements

Before opening or merging a pull request, run from the repository root:

```powershell
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
$env:RUSTDOCFLAGS = "-D warnings"
cargo doc --workspace --no-deps
trunk build
trunk build --release
```

- `cargo test --workspace` runs app `PlayState` unit tests, core unit and
  rules/history integration tests, and asset/license integration tests.
- `cargo clippy` must pass with `-D warnings`; `cargo doc` must succeed with
  warnings treated as errors.
- `cargo fmt --all -- --check` must report no diff.
- Changes affecting the browser shell must also pass `trunk build --release`
  and the manual browser verification checklist in
  [`docs/TESTING.md`](docs/TESTING.md), including desktop, tablet and mobile
  widths. Record the exact interactive scenarios verified.
- Add tests for new pure logic and regression tests for bug fixes. If a change
  cannot be tested automatically yet, state the manual verification performed
  in the pull request.
- Update `docs/TESTING.md` when test categories, commands or verification steps
  change.

## Documentation Requirements

Documentation is part of every milestone, not a follow-up task. In the same
change:

- **README.md** — update **Current Status**, test counts and any affected setup,
  commands, structure or licensing text. Never describe planned features as
  available.
- **CHANGELOG.md** — add a bullet under `[Unreleased]` for meaningful changes
  (new features, fixes, breaking changes, documentation milestones).
- **docs/ARCHITECTURE.md** and **docs/PROJECT_STRUCTURE.md** — update when
  crates, modules, dependencies, data flow, boundaries or important decisions
  change.
- **docs/ROADMAP.md** — move milestones or items between completed, current,
  planned and blocked as their real status changes.
- **docs/TESTING.md** — document new test categories and verification steps.
- **docs/decisions/** — add an ADR for a significant architecture, technology,
  licensing or scope decision, and link it from the index.
- **THIRD_PARTY_NOTICES.md** — update dependencies and assets whenever
  `Cargo.lock` or asset provenance changes.
- Rust documentation comments — keep `cargo doc --workspace --no-deps` clean
  and explain non-obvious logic.

## Contribution Workflow

1. **Discuss first for large changes.** Open an issue or discussion for new
   milestones, dependency changes, new crates, gameplay rules, asset licensing
   or public API changes. Significant decisions should be recorded as ADRs in
   `docs/decisions/`.
2. **Branch from the active integration branch.** Use a focused branch name,
   for example `feature/rules-foundation` or `fix/mobile-footer`.
3. **Keep commits focused.** Small, reviewable commits with clear messages
   (the existing history uses imperative summaries such as
   `feat: establish Caw & Check foundation shell`).
4. **Implement with tests and docs together.** Do not land code that leaves the
   README, changelog, roadmap or architecture docs contradicting reality.
5. **Run the full checks** listed under [Testing Requirements](#testing-requirements)
   and include the exact commands and results in the pull request.
6. **Open a pull request** describing the problem, approach, screenshots for UI
   changes (desktop and mobile), tests run, documentation updated and any
   remaining limitations.
7. **Do not force-push shared branches** or rewrite published history. Preserve
   existing branch history and review comments.

## Licensing of Contributions

By contributing to Caw & Check, you agree that your original contributions are
provided under the project's [GNU General Public License v3.0 or later
(GPL-3.0-or-later)](LICENSE). Do not submit third-party code, artwork, fonts,
data or other assets unless their license is compatible with GPL-3.0-or-later
and you include the required attribution and license text in
[`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md). If you are unsure, ask in an
issue before contributing the material. Any distribution of the compiled app
must comply with the GPL's corresponding-source and notice obligations.
