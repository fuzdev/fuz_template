# fuz_template

> starter template for SvelteKit web apps, Rust native tools, or both

fuz_template (`@fuzdev/fuz_template`) is a starter template for static
SvelteKit web apps, Rust native tools, or both, with the fuz stack. `molt`, its
one-shot wizard, turns a clone into a new project and strips the side you don't
need. The package is private, not published to npm.

Conventions and standing rules: the [fuz-stack skill](https://docs.fuz.dev/skills/fuz-stack).

```bash
gro check # typecheck, test, format check (run before committing)
```

It runs no ESLint, no build, and no cargo. CI adds the first two. Do not use Gro
for the Rust side — run cargo directly:

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --check
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
```

CI runs these in the `rust` job of `.github/workflows/check.yml`, all but the
format check with `--locked`. Run both sides whichever one you change: each molt
twin's tests check that twin's own anchors, and both twins anchor web files and
Rust files.

Where to look:

- **Editing a file that molt edits**, a version bump in
  `.github/workflows/check.yml` included: read [molt](#molt-self-eject-cli)
  first. `npm run molt -- check` and `cargo molt check` say whether an edit
  broke an anchor.
- **What molt asks, keeps, strips, and refuses**: the
  [README's molt section](README.md#molt). Every edit it makes is in
  `build_plan`, in `crates/molt/src/plan.rs`.
- **What a new project's `README.md`, `CLAUDE.md`, home page, and `Cargo.toml`
  say**: `crates/molt/templates/`. molt replaces this repo's copies whole. Two
  fragments are constants instead, in both `templates.rs` and `molt.ts`:
  `PAGE_DOCS_LINK` and `CLAUDE_DOCS_BULLET`.
- **The starter CLI**: `crates/app_cli`. molt renames the crate, and replaces
  `app_cli` only in the files `build_plan` names, so a new file that says
  `app_cli` has to be added there, in both twins.
- **Adding a file a new project shouldn't keep**, like a demo component, a test
  of one, or a root config file only one side uses: add its delete to
  `build_plan` in both twins. Nothing fails if you forget, because `molt check`
  looks only at the files the plan names.
- **SvelteKit, Svelte, and Vite config**: `vite.config.ts` (there is no
  `svelte.config.js`).

## Scope

### What fuz_template does NOT include

- Authentication or user management
- Database or backend
- Dynamic server-side content
- Production-ready components (demos only)

## molt (self-eject CLI)

molt is a one-shot wizard that personalizes the clone and then deletes
itself (like create-react-app's eject, or a spider shedding its skin). It
ships as **twin implementations** at full behavior parity — same flags, same
wizard, byte-identical output — so either toolchain suffices for ejecting:
`src/lib/molt.ts` (run via `npm run molt`) and the `molt` crate (run via the
cargo alias in `.cargo/config.toml`). The known gaps, in how each reads terminal
input, are in the `TODO` above `question` in `molt.ts`.

- **Requires a git repo with a clean tree** (exit 2 otherwise; `--force`
  overrides dirty, nothing overrides no-git).
  Applying to a dirty tree (only reachable via `--force`) always demands a
  dirty-specific confirmation — on the `--wetrun` path and the wizard path
  alike; `--wetrun` alone never skips it, and without a terminal the dirty
  apply is refused (exit 2). A terminal always confirms before
  applying, even with `--wetrun` — the only ungated write path is `--wetrun`
  on a clean tree without a terminal.
- **Self-verifying**: `cargo molt check` / `npm run molt -- check` and both
  twins' tests verify every anchor against the working tree, so an edit that
  breaks an anchor fails `cargo test` and `gro test` (and CI) at the same
  commit. They also fail when the root `Cargo.toml` and
  `crates/molt/templates/workspace_cargo.toml.in` differ outside the members
  and license lines, so edit those two together. When you edit an anchored
  file, update the anchors in `crates/molt/src/anchors.rs` **and** `molt.ts`
  (and the shared output templates in `crates/molt/templates/`) in the same
  change.
- **Plan-then-apply**: every file edit is anchored on exact current content;
  one unmatched anchor aborts before any write, and anchors re-verify after
  a confirm prompt, immediately before writing. Non-interactive runs write
  nothing without `--wetrun`. The one inexact anchor is the `svelte-docinfo`
  line in `package.json`, matched without its version.
- **Twin discipline**: the twins share identifier-level naming
  (`build_plan`/`verify`/`apply`/`apply_gate`/`FEATURES`…) and `molt.ts`'s
  sections mirror the crate's module seams. No test compares the twins, so make
  each behavior change, and its test, in both. The output templates are
  single-sourced in `crates/molt/templates/` (compiled into the Rust binary
  via `include_str!`, read at runtime by the TS twin). Each twin's plan
  deletes both implementations — the crate, `molt.ts`, `molt.test.ts`, and
  the `molt` npm script — so a molted project ships neither.
- **Adding a feature**: the registry lives in `crates/molt/src/features.rs` and
  its TS twin in `molt.ts` — new features are one entry + a plan fragment in each
  twin (the keep-all check sample derives from the registry). The ids are also
  written out in the flag help in `cli.rs` and `molt.ts`, and in the README's
  molt section.
- `sveltekit` and `rust` are the foundations: a project keeps at least one.
- `.cargo/` (which holds only the `cargo molt` alias), `CONTRIBUTING.md`, and
  the 0BSD `LICENSE` + `license` fields are deleted unconditionally — the
  license and the contributing guide are fuz.dev's, not the new project's.
  For the same reason, when `github-extras` is kept, molt replaces the funding
  handles with placeholders and points the issue templates' discussion links at
  the new project's repo url, if it has one.

## Web app

- `tsconfig.json` extends `$app/tsconfig` (written by `svelte-kit sync`)
- Keep the inline script in `src/app.html` byte for byte. It sets the color
  scheme before render, which prevents a flash of the wrong theme, and it is
  fuz_ui's `COLOR_SCHEME_SCRIPT`, which fuz_ui's default CSP admits by hash.
