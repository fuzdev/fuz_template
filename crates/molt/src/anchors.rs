//! Exact-content anchors into the template's files.
//!
//! molt and the template travel in the same repo at the same commit, so these
//! can be exact strings. `cargo molt check` (and this crate's tests) verify
//! every anchor still matches — when you edit an anchored spot in the
//! template, update the anchor here in the same change.

pub const PACKAGE_JSON_NAME: &str = "  \"name\": \"@fuzdev/fuz_template\",\n";
pub const PACKAGE_JSON_DESCRIPTION: &str =
    "  \"description\": \"starter template for SvelteKit web apps, Rust native tools, or both\",\n";
pub const PACKAGE_JSON_GLYPH: &str = "  \"glyph\": \"\u{2744}\",\n";
pub const PACKAGE_JSON_LOGO: &str = "  \"logo\": \"logo.svg\",\n";
pub const PACKAGE_JSON_LOGO_ALT: &str =
    "  \"logo_alt\": \"a friendly orange pixelated spider facing you\",\n";
pub const PACKAGE_JSON_LICENSE: &str = "  \"license\": \"0BSD\",\n";
pub const PACKAGE_JSON_HOMEPAGE: &str = "  \"homepage\": \"https://template.fuz.dev/\",\n";
pub const PACKAGE_JSON_REPOSITORY: &str =
    "  \"repository\": \"https://github.com/fuzdev/fuz_template\",\n";
/// The TS twin ejector's npm script — removed on eject along with the script
/// itself and its check test.
pub const PACKAGE_JSON_MOLT_SCRIPT: &str = "    \"molt\": \"node src/lib/molt.ts\",\n";

pub const LAYOUT_LOGO_IMPORT: &str =
    "\timport { logo_fuz_template } from '@fuzdev/fuz_ui/logos.ts';\n";
pub const LAYOUT_SITE_STATE: &str = "\t// `glyph` and `repo_url` derive from `pkg_json`; `icon` stays explicit (structured `SvgData`).\n\tsite_context.set(new SiteState({ icon: logo_fuz_template, pkg_json }));";
pub const LAYOUT_SITE_STATE_REPLACEMENT: &str = "\t// `glyph` and `repo_url` derive from `pkg_json`.\n\tsite_context.set(new SiteState({ pkg_json }));";
pub const LAYOUT_TITLE: &str = "<title>@fuzdev/fuz_template</title>";

pub const PAGE_MREOWS_IMPORT: &str = "import Mreows, { mreow_items } from '#lib/Mreows.svelte';";
pub const H1_FUZ_TEMPLATE: &str = "<h1 class=\"mt_xl2\">fuz_template</h1>";

// the docs system's tooling, stripped with the `docs` feature
/// A line prefix, not a whole line — the version churns with every upgrade,
/// so the plan removes the one line starting with it.
pub const PACKAGE_JSON_SVELTE_DOCINFO: &str = "    \"svelte-docinfo\": \"";
/// The svelte-docinfo line's required ending — its trailing comma proves it
/// isn't the last entry, whose removal would strand the previous line's comma.
pub const PACKAGE_JSON_SVELTE_DOCINFO_SUFFIX: &str = "\",\n";
pub const VITE_DOCINFO_IMPORT: &str = "import svelte_docinfo from 'svelte-docinfo/vite.js';\n";
pub const VITE_DOCINFO_PLUGIN: &str = "\t\tsvelte_docinfo({ onDuplicates: 'throw' }),\n";
pub const APP_D_TS_DOCINFO: &str = "// Registers ambient types for the `virtual:svelte-docinfo` module (Vite plugin).\n// eslint-disable-next-line @typescript-eslint/triple-slash-reference\n/// <reference types=\"svelte-docinfo/virtual-svelte-docinfo.js\" />\n";

// the github extras, personalized when kept
pub const FUNDING_GITHUB: &str = "github: ryanatkn";
/// The template's repo url as it appears in the issue-template discussion
/// links — replaced with the molted project's repo url when derivable.
pub const TEMPLATE_REPO_URL: &str = "https://github.com/fuzdev/fuz_template";

/// molt's note in the `.gitattributes` header, rewritten on eject so the
/// molted project's LF rule doesn't cite anchors that no longer exist.
pub const GITATTRIBUTES_MOLT_NOTE: &str = "# Force LF on checkout everywhere: molt's exact-content anchors embed `\\n`,\n# so a CRLF working tree (e.g. Windows autocrlf) would fail every anchor.\n";
pub const GITATTRIBUTES_MOLT_NOTE_REPLACEMENT: &str =
    "# Force LF on checkout everywhere, even under Windows autocrlf.\n";

pub const README_H1: &str = "# @fuzdev/fuz_template \u{2744}";
pub const CLAUDE_H1: &str = "# fuz_template\n";
pub const CNAME_CONTENT: &str = "template.fuz.dev";
pub const WORKSPACE_MEMBERS: &str = "members = [\"crates/app_cli\", \"crates/molt\"]";
/// The workspace manifest's license line — stripped on eject along with the
/// `LICENSE` file (a molted project chooses its own license).
pub const WORKSPACE_LICENSE: &str = "license = \"0BSD\"\n";

/// The starter CLI crate's name — molt renames every occurrence (and the
/// crate directory) to the chosen project name.
pub const APP_CLI_TOKEN: &str = "app_cli";
/// The starter CLI crate's placeholder description line.
pub const APP_CLI_DESCRIPTION: &str = "description = \"a CLI scaffolded by fuz_template's molt\"\n";
/// The starter CLI crate's license inheritance line, stripped on eject
/// (the workspace's license line goes with it).
pub const APP_CLI_LICENSE: &str = "license.workspace = true\n";

/// The workflow's header, rewritten when the `sveltekit` feature is
/// stripped — its link is the Node.js guide, and Node is gone.
pub const CI_HEADER: &str = "# Checks and builds the project. For more info:\n# https://help.github.com/actions/language-and-framework-guides/using-nodejs-with-github-actions\n";
pub const CI_HEADER_REPLACEMENT: &str = "# Checks the project.\n";

/// The comment inside `CI_BUILD_JOB` pointing at this file — removed on eject
/// when the job is kept, since molt's crate is gone.
pub const CI_BUILD_JOB_MOLT_COMMENT: &str = "    # molt anchors this job (crates/molt/src/anchors.rs) so stripping\n    # the sveltekit feature can remove it \u{2014} update the anchor when editing.\n";

/// The `build` job in `.github/workflows/check.yml`, with the blank line that
/// follows it — kept here as an exact-match anchor so stripping the
/// `sveltekit` feature can remove it. The `rust` job is always kept then, so
/// its anchor's leading newline is never needed alongside this one.
pub const CI_BUILD_JOB: &str = r"  build:
    # molt anchors this job (crates/molt/src/anchors.rs) so stripping
    # the sveltekit feature can remove it — update the anchor when editing.
    runs-on: ubuntu-latest
    timeout-minutes: 15

    strategy:
      matrix:
        node-version: ['24.14']

    steps:
      # persist-credentials: false keeps the GITHUB_TOKEN out of .git/config, so a
      # compromised build dependency can't read it. If you add a step that pushes
      # via git (deploy, tag, generated commit), set this back to true or
      # authenticate that step explicitly.
      - uses: actions/checkout@df4cb1c069e1874edd31b4311f1884172cec0e10 # v6.0.3
        with:
          persist-credentials: false
      - name: Use Node.js ${{ matrix.node-version }}
        uses: actions/setup-node@48b55a011bda9f5d6aeb4c2d9c7362e8dae4041e # v6.4.0
        with:
          node-version: ${{ matrix.node-version }}
          cache: npm
      - run: npm ci
      - run: npx @fuzdev/gro check --workspace --build --lint

";

/// The comment inside `CI_RUST_JOB` pointing at this file — removed on eject
/// when the job is kept, since molt's crate is gone.
pub const CI_RUST_JOB_MOLT_COMMENT: &str = "    # molt anchors this job (crates/molt/src/anchors.rs) so stripping\n    # the rust feature can remove it \u{2014} update the anchor when editing.\n";

/// The `rust` job appended to `.github/workflows/check.yml` — kept here as an
/// exact-match anchor so stripping the `rust` feature can remove it.
pub const CI_RUST_JOB: &str = r"
  rust:
    # molt anchors this job (crates/molt/src/anchors.rs) so stripping
    # the rust feature can remove it — update the anchor when editing.
    runs-on: ubuntu-latest
    timeout-minutes: 15

    steps:
      - uses: actions/checkout@df4cb1c069e1874edd31b4311f1884172cec0e10 # v6.0.3
        with:
          persist-credentials: false
      # The toolchain is pinned in rust-toolchain.toml, not stable: the
      # workspace runs clippy nursery lints at warn and this job denies warnings,
      # so a floating toolchain would fail CI whenever a new Rust release adds
      # a nursery lint. Bump the file deliberately. The runner's preinstalled
      # rustup installs that toolchain and its components from the file.
      - name: Install Rust
        run: |
          rustup toolchain install --no-self-update
          rustup show active-toolchain
      - run: cargo fmt --check
      - run: cargo clippy --locked --workspace --all-targets -- -D warnings
      - run: cargo test --locked --workspace
      - run: cargo doc --locked --workspace --no-deps
        env:
          RUSTDOCFLAGS: -D warnings
";
