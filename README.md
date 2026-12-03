> [!CAUTION]
> ### 🚨 STRICTLY EXPERIMENTAL — PROOF OF CONCEPT (PRE-ALPHA)
> 
> ![Status: Proof of Concept](https://img.shields.io/badge/Status-Proof_of_Concept-red?style=flat-square) ![Stage: Pre-Alpha](https://img.shields.io/badge/Stage-Pre--Alpha-critical?style=flat-square) ![Maintenance: Personal Use Only](https://img.shields.io/badge/Scope-Personal_Use_Only-important?style=flat-square) ![Issues: Closed](https://img.shields.io/badge/Issues_%26_PRs-Not_Accepted-inactive?style=flat-square)
>
> **PLEASE READ CAREFULLY BEFORE USING THIS SOFTWARE:**
> 
> * **Very Early Stage:** This project is currently a raw **Proof of Concept (PoC)** in a **pre-alpha** state. It is nowhere near production-ready and may contain severe bugs, breaking changes, or incomplete logic.
> * **Personal Use Only:** This repository is developed, maintained, and shared strictly for **personal use**. 
> * **No Support or Feature Requests:** Please **do not** open issues, bug reports, or feature requests. They will not be addressed or accepted at this stage of development.
> * **No Warranty:** This software is provided **"AS IS"**, without warranty of any kind, express or implied. You may use it strictly for **testing and evaluation purposes** at your own sole risk.

# githubtemplaterust / templaterust (0.1.2)

TODO: Once you have renamed the template using scripts/rename-me.sh, update and complete this README.md following the TODO instructions.

TODO: Update the badges and descriptions in this section to reflect the final application's purpose and functionality, without changing the formatting or structure. Keep the menu sections as they are.

<p align="center">
  <img src="https://img.shields.io/badge/rust-stable-000000?style=flat-square&logo=rust&logoColor=white" alt="Rust stable">
  <img src="https://img.shields.io/crates/v/githubtemplaterust?style=flat-square" alt="crates.io">
  <img src="https://img.shields.io/badge/license-GPL--3.0-491?style=flat-square" alt="License: GPL-3.0">
  <img src="https://img.shields.io/badge/platform-Linux-6A7EC2?style=flat-square&logo=terminal&logoColor=white" alt="Platforms">
</p>
<p align="center">
<strong>GitHub template for Rust app published on crates.io.</strong><br>A Rust CLI application shipped as a cargo-installable crate with crates.io OIDC Trusted Publishing release automation. It provides management commands for upgrade, uninstall, and version reporting; an automatic new-version check throttled by an idle-time cache; self-upgrade from crates.io or from the GitHub <code>develop</code> branch via <code>--develop</code>; a dual-source version report (installed / crates.io / GitHub); and a JSON configuration CLI (<code>version_check:disable-version-check</code>) with schema validation and atomic persistence.
</p>

<p align="center">
  <a href="#feature-highlights">Feature Highlights</a> |
  <a href="#quick-start">Quick Start</a> |
  <a href="#requirements">Requirements</a> |
  <a href="#users-guide">User's Guide</a> |
  <a href="#acknowledgments">Acknowledgments</a>
</p>

<p align="center">
  🚧 <strong>STAGE:</strong> PRE-ALPHA 📝 - Proof-of-Concept 🏗️ 🚧<br>
  ⚠️ <strong>IMPORTANT NOTICE</strong>: Created with <a href="https://github.com/Ogekuri/PI-useReq"><strong>PI-useReq/pi-usereq</strong></a> 🤖✨ ⚠️
</p>

# Feature Highlights

TODO: Complete this section with a brief, easy-to-read paragraph. It must contain a bulleted list summarizing the main features of the application that provide the greatest value to the user.

- **Published on crates.io**: install with `cargo install githubtemplaterust`; the package ships two binaries, `githubtemplaterust` (long name) and `templaterust` (short name), exposing the identical CLI.
- **Dual-source version report** (`--ver` / `--version`): installed, latest crates.io, and latest GitHub versions in aligned columns.
- **Automatic new-version check** before every run, throttled by an idle-time cache so no redundant network calls are made; switchable off through the configuration parameter `version_check:disable-version-check`.
- **Self-upgrade** from crates.io (`--upgrade`), forced full re-download (`--force`), or the GitHub `develop` branch (`--develop`).
- **One-command removal** (`--uninstall`) — on non-Linux systems the exact manual command is printed instead.
- **Colored console notifications** (bright green for availability, bright red for errors), hardcoded in the embedded internal color JSON of `src/githubtemplaterust/colors.rs`.
- **Configuration CLI** (`--get`, `--set`, `--unset`, `--print`, `--info`, `--print-raw`) with schema validation and atomic persistence.
- **Release automation**: a GitHub release for every version tag and OIDC Trusted Publishing to crates.io for `master` tags.

# Quick Start

TODO: Complete this section with a paragraph with the information needed for the immediate bring-up of the application to simplify first-time use. The described process must follow the flow: Installation -> Configuration -> Execution. Instructions must be clear and simple: OMIT all optional configuration details (which will go in the User's Guide).

1. **Install** the tool from crates.io:

   ```bash
   cargo install githubtemplaterust
   ```

2. **Configure** — optional: the application works out of the box with sensible defaults (bright green availability notes, bright red error notes, automatic version check enabled). Customization is described in the [User's Guide](#users-guide).

3. **Execute**:

   ```bash
   githubtemplaterust --help
   githubtemplaterust --ver
   ```

# Requirements

TODO: Complete this section with a list of prerequisites necessary for installing, configuring, or running the application, including dependencies on third-party applications or external services.

- **Rust toolchain (`cargo`)** — required to install, upgrade, uninstall, or run the tool locally from the repository.
- **`git`** — required only to install the development source with `--develop`, and by the repository tooling scripts.
- **Network access** — outbound HTTPS to `crates.io` (version check, upgrades) and `api.github.com` (latest-release query for the `--ver` report and `--develop` channel). The first local run through `scripts/githubtemplaterust.sh` also downloads the locked dependencies once (`cargo fetch --locked`); later runs work offline through `cargo run --frozen`.
- **Linux** — required for the `--upgrade` and `--uninstall` side effects; on any other platform the tool prints a warning and the exact manual command.
- **ANSI-capable terminal** — required for colored notifications.

# User's Guide

TODO: Complete this section with a description of detail in depth the installation, execution, and removal mechanisms of the application (Install/Uninstall). Include in this section all advanced configuration and customization aspects not described in the Quick Start.

## Install from crates.io (primary method)

```bash
cargo install githubtemplaterust
```

Upgrade and uninstall:

```bash
githubtemplaterust --upgrade
cargo uninstall githubtemplaterust
```

## Cargo alternative installation

Install through plain cargo from a git source or a local checkout:

```bash
# Install from the development branch of the GitHub repository
cargo install --git https://github.com/Ogekuri/GitHub-Template-Rust --branch develop

# Install from a local clone
cargo install githubtemplaterust --force --path .
```

## Install and upgrade from GitHub (non-primary development channel)

A dedicated, non-primary distribution channel hosts intermediate and test releases on GitHub: `https://github.com/Ogekuri/GitHub-Template-Rust`.

```bash
# Install from the GitHub repository
cargo install --git https://github.com/Ogekuri/GitHub-Template-Rust --branch develop

# Upgrade to the head of the GitHub develop branch (`--dev` is an alias of `--develop`)
githubtemplaterust --upgrade --dev
githubtemplaterust --upgrade --develop

# Forced full re-download and reinstallation variants
githubtemplaterust --upgrade --force
githubtemplaterust --upgrade --develop --force
```

`--upgrade --dev` and `--upgrade --develop` always install the head of the GitHub `develop` branch. The `--ver` report shows the GitHub release channel in the `Latest @ GitHub` row, which comes from the latest release tag of any branch and can therefore differ from the `develop` head.

## Run locally from the repository

```bash
./scripts/githubtemplaterust.sh --help
```

The launcher resolves the repository root and delegates to `cargo run --frozen --manifest-path <root>/Cargo.toml --bin githubtemplaterust -- <arguments>`, so the tracked `Cargo.lock` is never rewritten. Because the frozen run is offline, the launcher first probes the local cargo cache (`cargo fetch --frozen`); when a `Cargo.lock` dependency is missing it downloads the locked dependency set once with `cargo fetch --locked` (network access is required only for that download and `Cargo.lock` stays unchanged), and when the download is impossible it prints the recovery command on stderr and exits non-zero. Launcher progress goes to stderr only, so stdout is always the exact CLI output.

## Command reference

The full help screen (printed by `--help` or by running the tool with no arguments):

```text
Usage: githubtemplaterust [command] [options] (0.1.2)

Management Commands:
  --upgrade   - Reinstall githubtemplaterust on Linux; print manual command elsewhere.
  --uninstall - Uninstall githubtemplaterust on Linux; print manual command elsewhere.
  --ver       - Print the githubtemplaterust version.
  --version   - Print the githubtemplaterust version.
  --help      - Print the full help screen.

Configuration Commands:
  --get       - Print the value at Path as one JSON document.
  --set       - Parse Value into the schema type and persist it at Path.
  --unset     - Restore Path to its schema default and persist atomically.
  --print     - Print current values as a box-drawing tree, whole schema or at Path.
  --info      - Print parameter documentation with defaults, constraints, and examples.
  --print-raw - Print the exact bytes of the configuration JSON file.

Options:
  --dev       - With --upgrade: install from the GitHub development source (alias of --develop).
  --develop   - With --upgrade: install from the GitHub development source.
  --force     - With --upgrade: force full re-download and reinstallation.
```

### Version report (`--ver` / `--version`)

Prints the three-row report with aligned version columns and always refreshes the source queries, bypassing the idle-time gate:

```text
Current Installed  : X1.Y1.Z1
Latest @ crates.io : X2.Y2.Z2
Latest @ GitHub    : X3.Y3.Z3
```

A failed source prints `unknown (<reason>)` in place of the version, with a bright red note naming that source. The GitHub row strips the `v` prefix from the latest release tag.

### `--upgrade` variants (Linux)

| Command | Executed command |
| --- | --- |
| `--upgrade` | `cargo install githubtemplaterust` |
| `--upgrade --force` | `cargo install githubtemplaterust --force` |
| `--upgrade --develop` | `cargo install --git https://github.com/Ogekuri/GitHub-Template-Rust --branch develop` |
| `--upgrade --develop --force` | `cargo install --force --git https://github.com/Ogekuri/GitHub-Template-Rust --branch develop` |

Every forced variant executes its non-forced argv with one additional `--force` flag (A-16), and `--upgrade --dev` selects the same argv as `--upgrade --develop`. On non-Linux operating systems nothing is executed: the tool prints a warning and the matching manual command from the table. `--dev` and `--develop` are accepted exclusively as `--upgrade` modifiers; any other combination falls back to the normal dispatch behavior.

### `--uninstall` (Linux)

```bash
githubtemplaterust --uninstall
```

Executes `cargo uninstall githubtemplaterust` on Linux; on any other platform it prints a warning and the manual command `cargo uninstall githubtemplaterust`.

## Configuration

### Configuration file

The global configuration lives at `$HOME/.config/githubtemplaterust/config.json`. It is created with the schema defaults on the first configuration command and every update is validated against the schema and persisted atomically (the previous file is preserved if any step fails). No project-local configuration layer exists.

### Configuration schema

| Section | Parameter | Type | Allowed values | Default | Description |
| --- | --- | --- | --- | --- | --- |
| `version_check` | `disable-version-check` | Selection | `no`, `yes` | `no` | Disable the automatic online version check executed before argument parsing; `--ver` and `--version` stay active. |

### Configuration commands

Configuration paths are case-sensitive, colon-separated canonical tokens (`Section`, `Section:Parameter`); the schema defines the `version_check` section holding the `disable-version-check` Selection parameter.

| Command | Behavior |
| --- | --- |
| `--get <Path>` | Prints the resolved value as one valid JSON document on stdout. |
| `--set <Path> <Value>` | Parses `Value` into the schema type, validates, and persists atomically. |
| `--unset <Path>` | Restores the targeted parameter or section to its schema default. |
| `--print [Path]` | Renders current values as a box-drawing tree with `[Path: <canonical path>]` section headings. |
| `--info [Path]` | Renders per-parameter type, constraints, description, default, and shell-valid `--set` / `--unset` examples. |
| `--print-raw` | Writes the exact bytes of the configuration JSON file to stdout. |

Examples:

```bash
githubtemplaterust --print
githubtemplaterust --info
githubtemplaterust --print-raw

# Read, change, and restore the automatic version-check switch.
githubtemplaterust --get version_check:disable-version-check
githubtemplaterust --set version_check:disable-version-check yes
githubtemplaterust --unset version_check:disable-version-check
```

On any configuration failure the tool exits with code `1`, prints a diagnostic on stderr, and emits nothing on stdout.

### Notification colors (hardcoded)

Notification colors are not configurable. All colors live in one embedded internal JSON document (`COLOR_CONFIG_JSON`) inside `src/githubtemplaterust/colors.rs`:

- `notifications` assigns the new-version color `bright_green` (ANSI SGR 92) and the error color `bright_red` (ANSI SGR 91).
- `palette` maps every color token to its ANSI SGR prefix: `bright_green` (92), `bright_red` (91), `bright_yellow` (93), `bright_blue` (94), `bright_magenta` (95), `bright_cyan` (96), `bright_white` (97).

Both colors drive the version-check notifications; no CLI option, configuration parameter, or environment variable can alter them. Likewise the version-check endpoint, timeout, and idle-delays are hardcoded and are not part of the configuration schema.

# Documentation

TODO: Complete this section with all information that cannot be placed in the other sections due to requirement incompatibilities (e.g., architectural notes, design, etc.). Information must be well-organized into logical sub-sections (H2, H3), in the most appropriate order and following documentation best practices.

## Automatic version check

On every invocation the tool runs an online new-version check **before** argument parsing. The check is throttled by an idle-time cache:

- Cache file: `$HOME/.cache/githubtemplaterust/check_version_idle-time.json`.
- The HTTPS request to `https://crates.io/api/v1/crates/githubtemplaterust` runs only when the cache file is absent or the cached idle-time has elapsed (2-second timeout).
- A successful check refreshes the cache with a 3600-second idle-delay; a failed check (HTTP 429, 503, timeout, network error) reports a bright red error note and backs off with an 86400-second idle-delay.
- Setting `version_check:disable-version-check` to `yes` skips the automatic check entirely (no request, no cache write); an absent or malformed configuration file keeps the check enabled.
- `--ver` and `--version` bypass the gate and always query both sources (the crates.io API and `https://api.github.com/repos/Ogekuri/GitHub-Template-Rust/releases/latest`), regardless of the switch.

## Repository tooling scripts

| Script | Purpose |
| --- | --- |
| `scripts/githubtemplaterust.sh` | Local-run launcher delegating to `cargo run --frozen --manifest-path <root>/Cargo.toml --bin githubtemplaterust -- <arguments>`; prefetches the locked dependencies with `cargo fetch --locked` when the cargo cache is incomplete and reports the recovery command otherwise. |
| `scripts/build.sh` | Pre-built distribution packager: cleans the generated state, removes stale `target/package/*.crate`, runs `cargo build --release` and `cargo package --no-verify`, and assembles `dist/` with the bundle archive `githubtemplaterust-<version>-<triple>.tar.gz` (`bin/githubtemplaterust`, `bin/templaterust`, `README.md`, `LICENSE`), the `.crate` archive, and `SHA256SUMS`. |
| `scripts/clean.sh` | Removes every repository-internal execution-generated temporary artifact, restores the canonical startup state, and preserves the tracked `dist/` build artifacts. |
| `scripts/pre-release-check.sh` | Fail-fast release verification (shell syntax, `cargo check --all-targets`, `cargo test`, out-of-tree build, artifact validation) with baseline-guarded cleanup. |
| `scripts/rename-me.sh` | One-shot template instantiation: renames a copy of the template across file contents, filenames, and paths. |

`scripts/clean.sh` removes every `target/` directory at any depth, the `*.profraw` coverage raw data files, and the `lcov.info`, `cobertura.xml`, and `tarpaulin-report.html` coverage reports, preserving the `dist/` distribution directory with its tracked build artifacts. It is idempotent (absent targets are a successful no-op), never touches tracked files, untracked user files, `$HOME` application data, and never runs destructive git commands.

```bash
# Remove all execution-generated temporary artifacts
./scripts/clean.sh

# Build from the canonical cleaned state (also via clean.sh)
./scripts/build.sh
```

## Release automation

For every canonical version tag `vX.Y.Z` the release workflow (`.github/workflows/release-cargo.yml`) builds the pre-built distribution artifacts from the repository tree at the tagged commit through `scripts/build.sh` (the only build step), publishes `dist/` as a workflow artifact, and attaches every `dist/` file (bundle archive, `.crate` archive, `SHA256SUMS`) to the GitHub release for the direct GitHub distribution; when the tag belongs to `master`, the same source tree is published to crates.io through OIDC Trusted Publishing (`cargo publish` with the `id-token: write` permission). No pre-release check script runs inside the workflow; runners are pinned to `ubuntu-24.04` and every JavaScript action is pinned to a Node24-or-later major version.

## Using this repository as a template

This repository doubles as the GitHub template [`Ogekuri/GitHub-Template-Rust`](https://github.com/Ogekuri/GitHub-Template-Rust) for new Rust applications. Template initialization extracts a skeleton bundle into the working directory and resolves seven keywords (`%AUTHOR%`, `%DESCRIPTION%`, `%PROGRAM%`, `%SHORTNAME%`, `%SRCDIR%`, `%OWNER%`, `%REPOSITORY%`) across the repository files, then renames the skeleton script and module directories to the substituted names. The copied template is then instantiated under its final identity with `scripts/rename-me.sh`, which replaces the template identity strings across file contents, filenames, and paths and removes itself after a successful rename. The full procedure is specified in `usereq/docs/REQUIREMENTS.md`.

## Development and testing

```bash
# Run the unit-test suite
cargo test

# Run the heavy repository-tooling sandbox tests
cargo test -- --ignored

# Full release-readiness verification (fail-fast, leaves no artifacts)
./scripts/pre-release-check.sh
```

The test suite covers the help screen, version report, management-command argv variants, the gated version check and its cache, the configuration CLI and renderer, the release-workflow contract, the repository scripts, and the packaging metadata.

# License

TODO: Review all information regarding the application's usage license.

This project is licensed under the **GNU General Public License v3.0 only** (SPDX identifier `GPL-3.0-only`), as declared in `Cargo.toml`. The full license text is available in the [`LICENSE`](LICENSE) file.

Copyright (c) Francesco Rolando.

# Acknowledgments

TODO: Complete with acknowledgments to the authors of the projects/programs from which the application was derived and/or drew inspiration.

- **[Rust](https://www.rust-lang.org/)** and **[Cargo](https://doc.rust-lang.org/cargo/)** — the language and the packaging and distribution backbone of this template.
- **[PI-useReq](https://github.com/Ogekuri/PI-useReq)** — the requirement-driven agentic workflow used to specify, implement, and document this repository.
- **[Shields.io](https://shields.io)** — for the README badges.
