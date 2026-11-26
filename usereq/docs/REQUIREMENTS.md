# githubtemplaterust Requirements

## 1. Introduction

### 1.1 Document Rules
This document MUST follow these authoring rules (LLM-first, normative SRS):
- This document MUST be written and maintained in English.
- Use RFC 2119 keywords exclusively (MUST, MUST NOT, SHOULD, SHOULD NOT, MAY). Do not use "shall".
- In requirements sections, every bullet MUST be a requirement and MUST start with a unique, stable Requirement ID (e.g., **REQ-001**).
- Requirement IDs MUST be stable: never renumber, reuse, or repurpose an ID. Only the dedicated reorganization workflow may renumber and it MUST emit an old→new ID mapping.
- Requirement ID prefixes MUST be consistent; the prefixes PRJ (project functions), CTN (project constraints), DES (design/implementation mandates), REQ (functional behaviors), and TST (verification requirements) are defined here before first use.
- Each requirement MUST be atomic, single-sentence, and testable; target <= 35 words per requirement; split any compound behavior into separate IDs.
- Write for other LLM Agents and automated parsers (high semantic density; no filler).
- On every change to this document:
  - Keep the first line as a level-1 title beginning with `# `.
  - Do NOT add YAML front matter or in-document revision history; use git history / CHANGELOG.md for change tracking.

### 1.2 Project Scope
Project `githubtemplaterust`: a Rust CLI application published on crates.io (`https://crates.io/crates/githubtemplaterust`) and installable as a compiled binary via `cargo install githubtemplaterust`; `https://github.com/Ogekuri/GitHub-Template-Rust.git` at branch `develop` (the `develop` branch head) remains the optional development source of the `--upgrade --develop` variant; the repository doubles as the GitHub template `Ogekuri/GitHub-Template-Rust` ("GitHub template for Rust app", author Francesco Rolando); `scripts/rename-me.sh` instantiates a copied template into a renamed project across file contents, filenames, and paths.

Interface: text-only CLI in English; no GUI functionality is requested. Functional areas: management commands (`--help`, `--ver`, `--version`, `--upgrade`, `--uninstall`, with the `--develop` and `--force` modifiers of `--upgrade`) independent from core logic; automatic online new-version check against crates.io throttled by an idle-time JSON cache; `--ver` dual-source report covering crates.io and GitHub; colored console notifications. Configurability: version-check parameters (endpoint, timeout, and idle-delays) remain hardcoded constants and stay unexposed (CTN-008); the automatic online check itself is switchable through the schema parameter `version_check:disable-version-check` (REQ-042..REQ-045); the cache location derives from the `$HOME` environment variable; notification colors are hardcoded in the embedded internal color JSON of the dedicated module `colors.rs` (REQ-040); a JSON configuration CLI (`--get`, `--set`, `--unset`, `--print`, `--info`, `--print-raw`) persists schema state at `$HOME/.config/githubtemplaterust/config.json`. No application project-local configuration layer exists. Performance constraints: HTTPS timeout of 2 seconds; cache gating avoids redundant network calls.

Component model: the library in `src/lib.rs` and the module tree under `src/githubtemplaterust/` hold the shared CLI dispatch, management commands, and core logic; the binaries `src/main.rs` (`githubtemplaterust`) and `src/bin/templaterust.rs` (`templaterust`) invoke the identical dispatch; a dedicated version-check component performs the HTTPS queries (crates.io JSON API for the gated check and the report, GitHub releases API for the report), cache persistence, and notification rendering before argument parsing; `scripts/templaterust.sh` wraps local execution. Repository tooling: `scripts/build.sh` packages the release into `target/`, `scripts/clean.sh` removes every repository-internal execution-generated artifact so consecutive builds start from the identical state, and `scripts/pre-release-check.sh` verifies release readiness; `scripts/rename-me.sh` performs the one-shot template instantiation rename. The repository-local `.galias.conf` configures the external galias CLI for release version-number management across `README.md`, script headers, `Cargo.toml`, and `Cargo.lock` (DES-070).

Keyword substitution mapping (skeleton initialization):

| Keyword | Resolved value |
| --- | --- |
| `%AUTHOR%` | Francesco Rolando |
| `%DESCRIPTION%` | GitHub template for Rust app |
| `%PROGRAM%` | githubtemplaterust |
| `%SHORTNAME%` | templaterust |
| `%SRCDIR%` | githubtemplaterust |
| `%OWNER%` | Ogekuri |
| `%REPOSITORY%` | GitHub-Template-Rust |

Rename-instantiation mapping (`scripts/rename-me.sh`; literal source strings; a source string is active when its target value differs from it):

| Parameter | Source string occurrence |
| --- | --- |
| `--description` (mandatory) | `GitHub template for Rust app` |
| `--program` (mandatory) | `githubtemplaterust` |
| `--shortname` (mandatory) | `templaterust` |
| `--repository` (mandatory) | `GitHub-Template-Rust` |
| `--publishname` (mandatory) | program name inside `.github/workflows/release-npm.yml` (A-15) |
| `--author` (optional) | `Francesco Rolando` |
| `--owner` (optional) | `Ogekuri` |

Assumptions (non-normative; reversible interpretations of unspecified details):
- **A-01**: The literal `(x.y.z)` in the help usage line is a runtime placeholder for the current installed version; all remaining help text is printed verbatim.
- **A-02**: The six configuration commands are documented in the help screen under a `Configuration Commands:` section; the former `Commands:` section ending with the literal `...` line is removed.
- **A-03**: Cache JSON key names are unspecified; the implementation MUST choose stable descriptive keys (e.g., `last_check_epoch`, `last_check_human`, `idle_time_epoch`, `idle_time_human`) and use them consistently.
- **A-04**: A successful check with no newer release prints no notification and refreshes the cache with the standard 3600-second idle-delay.
- **A-05**: On a failed check, the cache last-check timestamp records the failed attempt time and idle-time equals attempt time plus 86400 seconds.
- **A-06**: After the automatic version check, execution always continues with normal argument parsing, regardless of the check outcome.
- **A-07**: Version-check messages use English wording, preserving the user-request semantics "version available" versus "installed version".
- **A-08**: The HTTPS client uses a synchronous blocking Rust HTTP client crate (e.g., `ureq`); no async runtime is mandated.
- **A-09**: "Linux" detection MAY use `std::env::consts::OS == "linux"` or equivalent; all other platforms take the manual-command branch.
- **A-10**: No unit tests were explicitly requested; Section 4 defines verification procedures for downstream development.
- **A-11**: The binary target names equal `%PROGRAM%` (`githubtemplaterust`, long name) and `%SHORTNAME%` (`templaterust`, short name); both deploy the identical CLI dispatch, and the help usage line keeps the `%PROGRAM%` name verbatim.
- **A-12**: The renamed skeleton copy (`src/templaterust/`) and the distributed application sources (`src/githubtemplaterust/`) coexist as prescribed by the user request.
- **A-13**: The GitHub breaking change rolling the `ubuntu-latest` label to Ubuntu 26.04 (October 19 - November 19, 2026) is mitigated by pinning the release-workflow runner to the explicit `ubuntu-24.04` label (behavior-preserving mitigation) instead of adopting `ubuntu-26.04`.
- **A-14**: After `scripts/rename-me.sh` execution, `Cargo.lock` may hold stale package names and hashes; refreshing it via `cargo update -p githubtemplaterust` or a plain `cargo build` is a post-rename user step outside the script scope.
- **A-15**: The current `.github/workflows/release-npm.yml` contains no program-name occurrence; the `--publishname` substitution is defined as a pre-pass over that file and is a no-op until such an occurrence exists, while the crates.io distribution name in `Cargo.toml` remains driven by `program`.
- **A-16**: `cargo install --force` subsumes the full re-download and reinstallation semantics of the forcing flags of the reference toolchain; the plain-upgrade and forced crates.io `--upgrade` variants therefore share one identical argv.
- **A-17**: Ephemeral on-the-fly execution without persistent installation has no standard Cargo equivalent; the equivalent capability is `cargo install githubtemplaterust` followed by executing the installed binary from `PATH`.
- **A-18**: Every HTTPS request carries a `User-Agent` header identifying the application, as required by the crates.io API access policy.
- **A-19**: The `--ver` label column pads to 18 characters because `Latest @ crates.io` (18 characters) is the longest report label.
- **A-20**: The release distribution format is the `.crate` archive produced by `cargo package` into `target/package/`; `scripts/build.sh` additionally produces release binaries under `target/release/`; the release workflow publishes from the tagged source tree, so no `target/` content is preserved across cleanup.

## 2. Project Requirements

### 2.1 Project Functions
- **PRJ-001**: MUST provide the Rust CLI application `githubtemplaterust`, published on crates.io, installable via `cargo install` from crates.io and via `cargo install --git` from the development branch.
- **PRJ-002**: MUST support local execution of the CLI through the launcher script `scripts/templaterust.sh`.
- **PRJ-003**: MUST provide text-based management commands `--help`, `--ver`, `--version`, `--upgrade`, and `--uninstall`, implemented independently from the core application logic.
- **PRJ-004**: MUST provide an automatic online new-version check that runs before CLI argument parsing and is throttled by an idle-time cache.
- **PRJ-005**: MUST provide a text-only CLI interface in English; no GUI functionality is required.
- **PRJ-006**: MUST provide configuration CLI commands `--get`, `--set`, `--unset`, `--print`, `--info`, and `--print-raw`, implemented additively without altering existing commands.
- **PRJ-007**: MUST provide `scripts/build.sh`, an executable Bash script generating the complete distribution package with the project's native build tooling into `target/`.
- **PRJ-008**: MUST provide `scripts/pre-release-check.sh`, an executable Bash script performing the full release-readiness verification and leaving no generated artifacts in the repository.
- **PRJ-009**: MUST provide `scripts/clean.sh`, an executable Bash script removing every repository-internal execution-generated temporary artifact while preserving tracked content and untracked user files.
- **PRJ-010**: MUST provide `scripts/rename-me.sh`, an executable Bash script renaming a template copy across file contents, filenames, and paths to the target project names.

### 2.2 Project Constraints
- **CTN-001**: MUST initialize the repository by extracting `../skell.tgz` into the working directory, overwriting existing files and preserving empty directories.
- **CTN-002**: MUST replace all seven keywords mapped in Section 1.2 with their resolved values in: `README.md`, `Cargo.toml`, `Cargo.lock`, `src/skell/main.rs`, `src/skell/core.rs`, `scripts/skell.sh`.
- **CTN-003**: MUST rename `scripts/skell.sh` to `scripts/templaterust.sh` after keyword substitution.
- **CTN-004**: MUST rename the `src/skell` directory to `src/templaterust` after keyword substitution.
- **CTN-005**: MUST generate application source files under `src/githubtemplaterust` following the pre-imposed skeleton schema.
- **CTN-006**: MUST hardcode the version-check HTTPS timeout to 2 seconds.
- **CTN-007**: MUST hardcode the standard idle-delay to 3600 seconds and the failure backoff idle-delay to 86400 seconds.
- **CTN-008**: MUST NOT expose configuration surfaces (CLI options or files) altering endpoint, timeout, or idle-delay values; the cache directory MUST derive from `$HOME`.
- **CTN-009**: MUST execute `--upgrade` and `--uninstall` side effects only on Linux, delegating to the installed `cargo` command-line tool.
- **CTN-010**: MUST NOT set `FORCE_JAVASCRIPT_ACTIONS_TO_NODE24` or `ACTIONS_ALLOW_USE_UNSECURE_NODE_VERSION` in `.github/workflows/release-npm.yml`.
- **CTN-011**: MUST NOT execute destructive git commands (`git clean -fdx`, `git reset --hard`) inside `scripts/build.sh`, `scripts/clean.sh`, or `scripts/pre-release-check.sh`.
- **CTN-012**: MUST validate `cargo` availability in `scripts/templaterust.sh` before delegation and terminate non-zero with a diagnostic naming `cargo` when missing.
- **CTN-013**: MUST delegate from `scripts/templaterust.sh` through `cargo run --frozen`, never rewriting the tracked `Cargo.lock`.
- **CTN-014**: MUST re-verify `scripts/rename-me.sh` at every source change, updating its substitution coverage when sources add or remove template-string occurrences, and MUST re-execute its test.

## 3. Requirements

### 3.1 Design and Implementation
- **DES-001**: MUST implement the application in Rust with `Cargo.toml` package metadata compatible with `cargo build`, `cargo install`, and crates.io publishing.
- **DES-002**: MUST declare in `Cargo.toml` every binary target, library target, and data file required for `.github/workflows/release-npm.yml` to publish a complete crate.
- **DES-003**: MUST expose exactly two binary targets, named `githubtemplaterust` and `templaterust`, both invoking the CLI dispatch defined in the `src/githubtemplaterust/` library modules.
- **DES-004**: MUST place application sources under `src/githubtemplaterust/` with the library entry in `src/lib.rs`, the primary binary entry in `src/main.rs`, and core logic in `core.rs`, mirroring the skeleton layout.
- **DES-005**: MUST isolate management commands (`--help`, `--ver`, `--version`, `--upgrade`, `--uninstall`) from core logic in the dedicated module `management.rs` or clearly separated functions.
- **DES-006**: MUST isolate the online version check (HTTPS query, cache persistence, notification rendering) in the dedicated module `version_check.rs` invoked before argument parsing.
- **DES-007**: MUST store the cache file at `$HOME/.cache/githubtemplaterust/check_version_idle-time.json`, creating missing parent directories.
- **DES-008**: SHOULD render notifications with ANSI SGR colors: bright green for availability, bright red for errors.
- **DES-009**: SHOULD follow the proposed repository layout below (depth-limited; generated and virtual directories omitted).

```
.
├── .github/
│   └── workflows/
│       └── release-npm.yml
├── .galias.conf
├── README.md
├── Cargo.toml
├── Cargo.lock
├── scripts/
│   ├── build.sh
│   ├── clean.sh
│   ├── pre-release-check.sh
│   ├── rename-me.sh
│   └── templaterust.sh
├── src/
│   ├── lib.rs
│   ├── main.rs
│   ├── bin/
│   │   └── templaterust.rs
│   ├── githubtemplaterust/
│   │   ├── mod.rs
│   │   ├── colors.rs
│   │   ├── config.rs
│   │   ├── config_render.rs
│   │   ├── core.rs
│   │   ├── management.rs
│   │   └── version_check.rs
│   └── templaterust/
│       ├── main.rs
│       └── core.rs
├── tests/
│   ├── githubtemplaterust.rs
│   └── rename_me.rs
└── usereq/
    └── docs/
        └── REQUIREMENTS.md
```

- **DES-010**: MUST define one canonical in-code configuration schema covering sections, parameters, types, constraints, defaults, and descriptions, driving validation, path resolution, display, and documentation output.
- **DES-011**: MUST isolate the configuration subsystem (schema, validation, atomic persistence, CLI handlers, renderer) in dedicated modules under `src/githubtemplaterust/`.
- **DES-012**: MUST render `--print` and `--info` through one shared data-driven renderer emitting UTF-8 box-drawing trees from typed configuration nodes.
- **DES-013**: MUST produce every table through one measured-width formatter rendering rectangular box-drawing rows anchored to the owning parameter detail prefix.
- **DES-014**: MUST persist `--set` and `--unset` updates atomically via a same-directory temporary file, fsync, atomic replace, and prior-file preservation on any failure.
- **DES-015**: MUST pin every JavaScript action referenced by `.github/workflows/release-npm.yml` to a major version whose declared runtime is Node24 or later.
- **DES-016**: MUST name the release workflow file `release-npm.yml`, matching the pending crates.io trusted publisher (project `githubtemplaterust`, repository `Ogekuri/GitHub-Template-Rust`, workflow `release-npm.yml`).
- **DES-017**: MUST publish the crate at the triggered tag commit to crates.io via `cargo publish` through OIDC trusted publishing granted `id-token: write`, only when the tag belongs to `master`.
- **DES-018**: MUST execute the GitHub release and crates.io publish jobs for every canonical version tag on any branch, gating only the crates.io publish job on the `master` branch check.
- **DES-019**: MUST keep `README.md` documenting crates.io installation as the primary method, a Cargo alternative-installation section covering installation from the development branch, and a dedicated non-primary section for installation from GitHub with the `--develop` upgrade.
- **DES-020**: MUST implement `scripts/build.sh` in Bash, resolving the repository root independently of the invocation directory and handling paths containing spaces.
- **DES-021**: MUST validate required build tooling (`git`, `cargo`) before building and terminate non-zero when any required tool is missing.
- **DES-022**: MUST build release binaries and the distributable crate by executing `cargo build --release` and `cargo package --no-verify` from the repository root.
- **DES-023**: MUST remove from `target/package/` every previously generated `*.crate` artifact at any version before packaging, preserving every other file.
- **DES-024**: MUST terminate non-zero with a diagnostic when the build fails or when `target/package/` lacks at least one `.crate` file.
- **DES-025**: MUST print a final summary listing every produced artifact found in `target/package/` and `target/release/`.
- **DES-026**: MUST implement `scripts/pre-release-check.sh` in Bash, resolving the repository root independently of the invocation directory and handling paths containing spaces.
- **DES-027**: MUST execute checks fail-fast, terminating non-zero on the first failed mandatory check with a diagnostic naming the failed check.
- **DES-028**: MUST validate the mandatory toolchain (`git`, `cargo`) and treat any missing tool as a failed check.
- **DES-029**: MUST validate tracked shell scripts with `bash -n` and run ShellCheck on them when ShellCheck is installed.
- **DES-030**: MUST type-check all tracked Rust sources and test targets with `cargo check --all-targets` and treat any error as a failed check.
- **DES-031**: MUST execute the complete test suite via `cargo test` and treat any test failure as a failed check.
- **DES-032**: MUST perform the complete build into a temporary output directory outside the repository via the toolchain target-directory override, generating no build artifacts inside the repository tree.
- **DES-033**: MUST verify the built release artifacts exist and are structurally valid (readable gzip `.crate` archive and release binary) and treat any invalid artifact as a failed check.
- **DES-034**: MUST remove, on success and on failure, every artifact, cache, and temporary file generated by the execution, using trap-based exit and signal handling.
- **DES-035**: MUST terminate non-zero when final cleanup fails, even when all checks passed, and MUST NOT mask the original check outcome.
- **DES-036**: MUST restrict cleanup to paths generated by the execution and MUST NOT delete user files, tracked content, or pre-existing modifications.
- **DES-037**: MUST verify repository integrity at completion by comparing `git status --porcelain --ignored` output with the pre-execution baseline.
- **DES-038**: MUST print readable per-phase logs and a final summary reporting the overall outcome and the failed phase on any failure.
- **DES-040**: MUST keep `.gitignore` excluding the `target/` directory so no generated Rust artifact or release archive becomes tracked.
- **DES-041**: MUST pin the `runs-on` label of every job in `.github/workflows/release-npm.yml` to the explicit label `ubuntu-24.04` and MUST NOT use the `ubuntu-latest` label.
- **DES-042**: MUST source every release-workflow artifact exclusively from the crate source tree at the tagged release commit, obtained by checking out that commit.
- **DES-043**: MUST NOT execute `scripts/build.sh`, `scripts/pre-release-check.sh`, or any build or build-preparatory step in the release workflow, beyond the packaging `cargo publish` performs inherently.
- **DES-044**: MUST implement `scripts/clean.sh` in Bash, resolving the repository root independently of the invocation directory and handling paths containing spaces.
- **DES-045**: MUST validate the required clean tooling (`git`) before removing and terminate non-zero naming any missing tool.
- **DES-046**: MUST remove every `target/` directory at any depth under the repository root.
- **DES-047**: MUST remove the coverage raw data files `*.profraw` whenever present under the repository root.
- **DES-048**: MUST remove the coverage report files `lcov.info`, `cobertura.xml`, and `tarpaulin-report.html` whenever present under the repository root.
- **DES-049**: MUST treat every absent cleanup target as a successful no-op, terminate non-zero on any removal failure, and log each handled target with a final summary.
- **DES-050**: MUST restrict `scripts/clean.sh` removals to the enumerated generated paths and MUST NOT delete tracked files, untracked user files, or `$HOME` application data.
- **DES-051**: MUST execute `scripts/clean.sh` from `scripts/build.sh` after toolchain validation and before every build action, terminating non-zero when the cleanup fails.
- **DES-052**: MUST guarantee that two consecutive `scripts/build.sh` executions perform the build from the identical generated-path startup state.
- **DES-053**: MUST draw every `--print` and `--info` table using exclusively the characters `─`, `│`, `╭`, `╮`, `╰`, `╯`, `├`, `┤`, `┬`, `┴`, `┼`, `═`, `╞`, `╪`, `╡`.
- **DES-054**: MUST render table outer borders with rounded corners: `╭`/`╮` on the top border, `╰`/`╯` on the bottom border, `┬`/`┴` column junctions.
- **DES-055**: MUST separate each table header row from the content rows with the double-line border built from `╞`, `═`, `╪`, `╡`.
- **DES-056**: MUST separate consecutive table content rows with the single-line border built from `├`, `─`, `┼`, `┤`.
- **DES-057**: MUST declare a stable Rust edition, `2021` or later, in the `[package]` section of `Cargo.toml`.
- **DES-058**: MUST expose schema section lookup through a public `config` API consumed by `config_render`, without accessing module-private schema indices.
- **DES-059**: MUST keep every README.md executed-command row byte-identical to the exact argv mandated by REQ-003, REQ-032, REQ-035, and REQ-036.
- **DES-060**: MUST keep README.md configuration and color documentation consistent with the canonical schema (REQ-042) and the hardcoded color policy (REQ-040, CTN-008).
- **DES-061**: MUST implement `scripts/rename-me.sh` in Bash resolving the template root from the script location, independent of the invocation directory and handling paths containing spaces.
- **DES-062**: MUST accept mandatory parameters `--description`, `--program`, `--shortname`, `--repository`, and `--publishname`, terminating non-zero with a usage diagnostic when any is missing, empty, or newline-bearing.
- **DES-063**: MUST accept optional `--author` and `--owner` whose omission preserves the `Francesco Rolando` and `Ogekuri` source strings.
- **DES-064**: MUST replace every active source-string occurrence inside all template text file contents, excluding the script itself, `.git`, `temp/`, and generated directories.
- **DES-065**: MUST order substitutions so `githubtemplaterust` is replaced before its substring `templaterust`.
- **DES-066**: MUST rename every file and directory whose name contains an active source string, applying the same mapping deepest-first.
- **DES-067**: MUST substitute program-name occurrences inside `.github/workflows/release-npm.yml` with `publishname` before the global `program` substitution (A-15).
- **DES-068**: MUST terminate non-zero with a diagnostic when any substitution, rename, or residual verification step fails.
- **DES-069**: MUST verify after renaming that no active source string remains in any processed content, filename, or path, and MUST remove `scripts/rename-me.sh` only after full success.
- **DES-070**: MUST provide `.galias.conf` at the repository root as the galias configuration file driving release version-number management.
- **DES-071**: MUST define exactly four `ver_rules` selecting `README.md`, `scripts/**/*.sh`, `Cargo.toml`, and `Cargo.lock`, each regex capturing the release version in group 1.
- **DES-072**: MUST anchor the `Cargo.toml` and `Cargo.lock` regexes to the `githubtemplaterust` package entry so dependency package versions never match.
- **DES-073**: MUST configure `.galias.conf` with branches `master`, `develop`, `work`, `build_script` `scripts/build.sh`, and `pre_release_check` `scripts/pre-release-check.sh`.

### 3.2 Functions
- **REQ-001**: MUST print the verbatim English help screen (template below) when invoked with `--help` or with no arguments.

```
Usage: githubtemplaterust [command] [options] (x.y.z)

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
  --develop   - With --upgrade: install from the GitHub development source.
  --force     - With --upgrade: force full re-download and reinstallation.
```

- **REQ-002**: MUST print for `--ver` and `--version` the three-row version report with aligned version columns, bypassing the idle-time gate and cache file.
- **REQ-003**: MUST execute `cargo install githubtemplaterust --force` when `--upgrade` runs on Linux without `--force`, upgrading the installed binary from crates.io.
- **REQ-004**: MUST NOT execute any upgrade command on non-Linux operating systems; MUST print a warning and the manual command of REQ-003 or REQ-035 matching the requested variant instead.
- **REQ-005**: MUST execute `cargo uninstall githubtemplaterust` when `--uninstall` runs on Linux.
- **REQ-006**: MUST NOT execute any uninstall command on non-Linux operating systems; MUST print a warning and the manual command of REQ-005 instead.
- **REQ-007**: MUST run the automatic version check before argument parsing on every invocation, subject to REQ-008 gating and REQ-043 suppression; `--ver` and `--version` bypass the gate.
- **REQ-008**: MUST perform the HTTPS request only when the cache file is absent or the current epoch is greater than or equal to the cached idle-time; otherwise skip the check.
- **REQ-009**: MUST query `https://crates.io/api/v1/crates/githubtemplaterust` with a 2-second timeout whenever the check executes.
- **REQ-010**: MUST persist, after every executed check, a cache JSON containing four fields: last-check epoch, last-check human-readable, idle-time epoch, idle-time human-readable.
- **REQ-011**: MUST compute the idle-time epoch as the last-check epoch plus the applicable idle-delay: 3600 seconds on success, 86400 seconds on failure.
- **REQ-012**: MUST print a bright green message comparing the available crates.io version with the installed version when a newer crates.io version is found.
- **REQ-013**: MUST refresh the cache with the standard 3600-second idle-delay after every successful HTTPS check, regardless of comparison outcome (A-04).
- **REQ-014**: MUST print a bright red message reporting the encountered error for any failed HTTPS check (HTTP 429, 503, timeout, or network error).
- **REQ-015**: MUST write the cache with an idle-delay of 86400 seconds after any failed HTTPS check (A-05).
- **REQ-016**: MUST provide `--get Path` printing the resolved value as one valid JSON document on stdout without decoration, labels, or confirmations.
- **REQ-017**: MUST provide `--set Path Value` parsing Value into the schema type and persisting the fully validated configuration atomically.
- **REQ-018**: MUST provide `--unset Path` restoring the targeted parameter or section to its schema default and persisting atomically.
- **REQ-019**: MUST provide `--print [Path]` rendering current values as a box-drawing tree whose section headings carry `[Path: <canonical path>]`.
- **REQ-020**: MUST provide `--info [Path]` rendering per-parameter type, constraints, description, default, and complete shell-valid `--set` and `--unset` command examples.
- **REQ-021**: MUST provide `--print-raw` writing the exact bytes of the global configuration JSON file to stdout without reformatting or added text.
- **REQ-022**: MUST resolve configuration paths as case-sensitive, colon-separated canonical tokens and reject unknown or misplaced tokens with a stderr diagnostic.
- **REQ-023**: MUST exit 1 with a clear stderr diagnostic on any configuration CLI failure, emit valid output on stdout only, and print nothing on failure.
- **REQ-026**: MUST color version-check notifications with the ANSI prefixes from the embedded internal color JSON of the dedicated module `src/githubtemplaterust/colors.rs`.
- **REQ-027**: MUST format each `--ver` report row as `<label padded to 18 characters> : <version>`, rendering the labels `Current Installed`, `Latest @ crates.io`, and `Latest @ GitHub` with aligned version numbers.
- **REQ-028**: MUST fill the `Latest @ crates.io` report row with the latest version from `https://crates.io/api/v1/crates/githubtemplaterust`.
- **REQ-029**: MUST fill the `Latest @ GitHub` report row with the latest release tag from `https://api.github.com/repos/Ogekuri/GitHub-Template-Rust/releases/latest`, stripped of its `v` prefix.
- **REQ-030**: MUST print `unknown (<reason>)` in place of the version for a failed report source, `<reason>` naming the encountered error, plus a bright red note naming that source.
- **REQ-031**: MUST update the version-check cache from the report crates.io outcome only: 3600-second idle-delay on success, 86400-second idle-delay on failure.
- **REQ-032**: MUST execute `cargo install githubtemplaterust --force --git https://github.com/Ogekuri/GitHub-Template-Rust.git --branch develop` when `--upgrade --develop` runs on Linux without `--force`.
- **REQ-033**: MUST NOT execute any develop-upgrade command on non-Linux operating systems; MUST print a warning and the manual command of REQ-032 or REQ-036 matching the requested variant instead.
- **REQ-034**: MUST interpret `--develop` exclusively as a source modifier of `--upgrade`, leaving every other argument combination to the existing dispatch behavior.
- **REQ-035**: MUST execute `cargo install githubtemplaterust --force` when `--upgrade --force` runs on Linux, forcing full re-download and reinstallation from crates.io (A-16).
- **REQ-036**: MUST execute `cargo install githubtemplaterust --force --git https://github.com/Ogekuri/GitHub-Template-Rust.git --branch develop` when `--upgrade --develop --force` runs on Linux.
- **REQ-037**: MUST apply the full forcing behavior only to the `--force` variants of `--upgrade`; non-forced variants MUST execute their upgrading argv without additional forcing flags.
- **REQ-038**: MUST interpret `--force` exclusively as an auxiliary modifier of `--upgrade`, leaving every other argument combination to the existing dispatch behavior.
- **REQ-039**: MUST list every implemented command flag in the `--help` screen under Management Commands or Configuration Commands, each with a one-line English description.
- **REQ-040**: MUST hold every notification color name and its ANSI SGR prefix in one embedded JSON document inside the dedicated module `src/githubtemplaterust/colors.rs`.
- **REQ-041**: MUST assign the embedded JSON new-version color `bright_green` and error color `bright_red`, exposing both ANSI prefixes via `colors.notification_colors`.
- **REQ-042**: MUST define the canonical schema parameter `version_check:disable-version-check` as a Selection parameter with allowed values `no` and `yes` and schema default `no`.
- **REQ-043**: MUST skip the automatic version check entirely, executing no HTTPS request and no cache write, when `disable-version-check` is set to `yes`.
- **REQ-044**: MUST treat an absent, unreadable, malformed, or non-object configuration file as `disable-version-check` unset, keeping the REQ-007 check enabled.
- **REQ-045**: MUST keep the `--ver` and `--version` report active with its REQ-002 fetches and REQ-031 cache update regardless of the `disable-version-check` value.
- **REQ-046**: MUST treat version-check cache persistence as best effort: a failing cache write MUST NOT raise, print, or alter exit status and argument dispatch (refines REQ-010, A-06).
- **REQ-047**: MUST compare versions by tolerant tuple parsing: every dot-separated component contributes its leading integer digits; missing or non-numeric prefixes evaluate as zero.
- **REQ-048**: MUST execute the identical CLI dispatch of the `githubtemplaterust` binary when invoked through the deployed `templaterust` short-name binary.

## 4. Test Requirements
- **TST-001**: MUST verify REQ-001 and REQ-039 by running the CLI with no arguments and with `--help`; pass iff stdout equals the 3.2 template with `(x.y.z)` replaced by the current version.
- **TST-002**: MUST verify REQ-002 by invoking `--ver` and asserting the three-row aligned report prints and the fetches execute even with an unexpired cache file.
- **TST-003**: MUST verify REQ-003, REQ-005, REQ-032, REQ-035, and REQ-036 on Linux (or a mocked platform) by asserting the exact crates.io, forced crates.io, develop, forced develop, and uninstall `cargo` command strings execute.
- **TST-004**: MUST verify REQ-004, REQ-006, and REQ-033 by simulating a non-Linux platform and asserting no `cargo` subprocess spawns while the warnings and manual commands print.
- **TST-005**: MUST verify REQ-007, REQ-008, and REQ-009 with a mocked crates.io endpoint: absent cache triggers one request; unexpired cache triggers none; timeout equals 2 seconds.
- **TST-006**: MUST verify REQ-010, REQ-011, REQ-012, and REQ-013 by mocking a newer-release response; pass iff bright green output prints and the cache holds four fields with idle-time equal to check time plus 3600.
- **TST-007**: MUST verify REQ-014 and REQ-015 by mocking an HTTP 503 response; pass iff a bright red error message prints and cache idle-time equals attempt time plus 86400.
- **TST-008**: MUST verify `--print` and `--info` against complete golden outputs of the schema-shaped tree: the `Application_Configuration` root with every schema section and stale-schema tolerance.
- **TST-009**: MUST verify tree structural invariants and table alignment: real-node edges match schema topology and every detail line carries its owner prefix.
- **TST-010**: MUST verify the configuration CLI with isolated `$HOME` by asserting unknown paths are rejected with exit 1 and a stderr diagnostic, canonical `version_check` paths round-trip through `--get`, `--set`, and `--unset`, and `--print`, `--info`, and `--print-raw` emit schema-consistent outputs.
- **TST-011**: MUST verify REQ-026 and REQ-041 by asserting the version-check notifications render with the hardcoded bright green and bright red ANSI prefixes from the embedded color JSON.
- **TST-012**: MUST verify DES-015 and CTN-010 by parsing `.github/workflows/release-npm.yml` and asserting every `uses:` pin meets the Node24-or-later runtime constraint with no fallback variable present.
- **TST-013**: MUST verify REQ-027 through REQ-031 with mocked crates.io and GitHub payloads: exact aligned rows, `unknown (<reason>)` rows plus red notes on failures, and cache deltas driven only by the crates.io outcome.
- **TST-014**: MUST verify REQ-032, REQ-033, REQ-034, REQ-036, and REQ-038 by asserting the exact develop argv variants on Linux, the warning and matching manual command on non-Linux, and no upgrade dispatch for `--develop` or `--force` alone.
- **TST-015**: MUST verify DES-016, DES-017, and DES-018 by parsing `.github/workflows/release-npm.yml` and asserting the OIDC publish job with `id-token: write` runs only for `master` tags while the release job runs for every tag.
- **TST-016**: MUST verify DES-021, DES-022, DES-023, DES-024, DES-025, and DES-052 by executing `./scripts/build.sh` twice; pass iff both runs exit 0, both start from the identical cleaned startup state, `target/package/` holds exactly one `.crate` file, and stale artifacts do not accumulate.
- **TST-017**: MUST verify DES-026 through DES-038 by executing `./scripts/pre-release-check.sh`; pass iff exit code is 0 and `git status --porcelain --ignored` equals the pre-execution baseline.
- **TST-018**: MUST verify DES-027, DES-034, and DES-035 in an isolated repository copy with an injected failing tool; pass iff exit code is non-zero, the diagnostic names the failed phase, and no generated artifacts remain.
- **TST-019**: MUST verify DES-040 with `git check-ignore -v --no-index`; pass iff `target/` is ignored so no generated Rust artifact or `.crate` release archive becomes tracked.
- **TST-020**: MUST verify DES-041 by parsing `.github/workflows/release-npm.yml` and asserting every `runs-on` value equals `ubuntu-24.04` and no `ubuntu-latest` label remains.
- **TST-021**: MUST verify DES-042 and DES-043 by parsing `.github/workflows/release-npm.yml`; pass iff the release and publish jobs check out the tag and consume the source tree at the tagged commit, and no build, `scripts/build.sh`, `scripts/pre-release-check.sh`, or build-preparatory step executes.
- **TST-022**: MUST verify DES-044 through DES-050 by executing `scripts/clean.sh` twice in a sandbox repository seeded with generated paths, a tracked file, and an untracked user file; pass iff the first run removes every generated path, the preserved content survives both runs, and the second run exits 0 as a removal-free no-op.
- **TST-023**: MUST verify DES-051 and CTN-011 by parsing `scripts/build.sh`, `scripts/clean.sh`, and `scripts/pre-release-check.sh`; pass iff the pre-build cleanup delegates to `scripts/clean.sh` before the `target/package/` stale-artifact removal and no destructive git command appears in any of the three scripts.
- **TST-024**: MUST verify DES-053, DES-054, DES-055, and DES-056 by asserting every `--print` and `--info` table line uses only the mandated glyphs with rounded corners, the double-line header separator, and single-line row separators.
- **TST-025**: MUST verify REQ-042, REQ-043, and REQ-044 in an isolated `$HOME` by asserting the gated check performs no HTTPS request call and no cache write when `disable-version-check` is `yes`, and executes when the parameter holds the default or the configuration file is absent or malformed.
- **TST-026**: MUST verify REQ-045 by asserting `--ver` fetches crates.io and GitHub and refreshes the cache even when `disable-version-check` is `yes`.
- **TST-027**: MUST verify REQ-046 with an unwritable cache directory in an isolated `$HOME`: the CLI still dispatches, exits 0, and prints no traceback.
- **TST-028**: MUST verify REQ-047 with a mocked crates.io version carrying a non-integer suffix (e.g. `9.9.9rc1`): no error note prints and comparison uses leading integers.
- **TST-029**: MUST verify CTN-012 and CTN-013 against `scripts/templaterust.sh`: a `cargo`-less PATH exits non-zero with a diagnostic and the delegation argv contains `--frozen`.
- **TST-030**: MUST verify DES-057 by parsing `Cargo.toml`: the `[package]` section declares `edition` with value `2021` or later.
- **TST-031**: MUST verify DES-003 and REQ-048 by parsing `Cargo.toml` and the `src/` tree: exactly the binary targets `githubtemplaterust` (`src/main.rs`) and `templaterust` (`src/bin/templaterust.rs`) exist, both invoking the shared library dispatch.
- **TST-032**: MUST verify DES-059 and DES-060 by parsing `README.md`: upgrade rows match the mandated argv and no schema-empty or configurable-color claims remain.
- **TST-033**: MUST verify `scripts/rename-me.sh` by copying the template working tree into `temp/`, executing the copied script with all seven parameters, and asserting exit status 0.
- **TST-034**: MUST pass TST-033 iff no source string remains in any copied text-file content, filename, or path (binary archives excluded from content scanning).
- **TST-035**: MUST verify DES-070 through DES-073 by parsing `.galias.conf` and asserting every rule extracts only versions equal to the `Cargo.toml` package version across all tracked matches.
- **TST-036**: MUST derive every unit-test expectation of the installed program version from the compiled `VERSION` constant (`Cargo.toml` package version) because galias manages release version numbers (DES-070).
- **TST-037**: MUST express every mocked crates.io release version that the automatic check compares as the `VERSION` constant or a constant-derived older value, keeping gated-check tests valid across galias release bumps.
