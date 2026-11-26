# Changelog

## [0.0.2](https://github.com/Ogekuri/GitHub-Template-Rust/releases/tag/v0.0.2) - 2026-11-26
### ⛰️  Features
- package pre-built dist/ artifacts and attach them to the GitHub release [useReq] *(build)*
  build.sh assembles dist/ with the bundle archive githubtemplaterust-<version>-<triple>.tar.gz, the .crate archive, and SHA256SUMS (DES-074 to DES-082); release workflow: new build job runs scripts/build.sh and uploads dist/ (DES-084 to DES-086); release job restores it and attaches every file (DES-087, DES-088); clean.sh removes dist/ (DES-090); .gitignore excludes dist/ (DES-089); rename-me.sh prunes dist/ (DES-064); SRS: PRJ-007, DES-018, DES-025, DES-042, DES-043, TST-016, TST-021, TST-022 adjusted; DES-074 to DES-090, TST-038, TST-039, A-21, A-22 added; tests: workflow, clean, build double-run, and .gitignore contracts updated (TST-012, TST-015, TST-016, TST-020 to TST-023, TST-038, TST-039)
- Downgrade version number to 0.0.0.
- adapt .galias.conf ver_rules to Rust cargo layout [useReq] *(galias)*
  Replace the copied Python/astral-uv ver_rules with the Rust project layout:
  drop src/**/*.py, pyproject.toml, and uv.lock rules; add Cargo.toml and
  Cargo.lock rules anchored to the githubtemplaterust package entry so
  dependency versions never match. Keep README.md and scripts/**/*.sh rules,
  branches master/develop/work, and build/pre-release script paths.
  SRS: add DES-070..DES-073 and TST-035; document .galias.conf in scope and
  layout. Verified: galias ver -> 0.1.0 (exit 0); rename_me tests 3/3.
- Add .galias.conf config file.

### 🏗️  Implementations
- port Astra-UV CLI to Rust with crates.io release workflow [useReq] *(core)*
  Implement githubtemplaterust from scratch per usereq/docs/REQUIREMENTS.md (Python Astra-UV port).
  Library src/githubtemplaterust (core, management, version_check, colors, config, config_render) plus the githubtemplaterust and templaterust binaries.; Bash scripts: templaterust.sh, build.sh, clean.sh, pre-release-check.sh, rename-me.sh.; Release workflow .github/workflows/release-npm.yml publishing to crates.io through OIDC trusted publishing.; Tests: tests/githubtemplaterust.rs (52 tests plus 3 opt-in heavy tests) and tests/rename_me.rs (3 tests).; Documentation: README.md, usereq/docs/WORKFLOW.md, usereq/docs/REFERENCES.md.; Deviation: scripts/build.sh runs cargo package --no-verify because cargo rejects --release for package (DES-022).

### 🐛  Bug Fixes
- Update .gitignore file.
- prefetch locked deps before the frozen run in templaterust.sh [useReq] *(launcher)*
  `scripts/templaterust.sh` aborted with exit 101 (`no matching package named ... found`) on a cargo home without the Cargo.lock dependencies, because `cargo run --frozen` resolves offline (PRJ-002).; Add an offline `cargo fetch --frozen` probe and one `cargo fetch --locked` download when the cache is incomplete; Cargo.lock is never rewritten (CTN-013).; When the prefetch is impossible, print the recovery command on stderr and exit 1; stdout stays the exact CLI output (REQ-016, REQ-021, REQ-023).; Tests: recovery-path reproducer plus opt-in fresh-cache download reproducer (TST-029).; Docs: README launcher description.

### 🚜  Changes
- derive installed-version expectations from VERSION constant [useReq] *(tests)*
  Add TST-036/TST-037: unit tests derive every installed-version
  expectation from the compiled VERSION constant and express gate-mocked
  crates.io release versions relative to it, because .galias.conf
  (DES-070..073) owns release version-number management across tracked
  files. Replaces hard-coded 0.1.0/0.0.1 literals that broke the report,
  cache-gate, and disable-version-check suites after galias bumps.
- align DES-022 with cargo package --no-verify [useReq] *(requirements)*
  DES-022 now mandates `cargo build --release` and `cargo package --no-verify`; cargo rejects `--release` for the package subcommand.; No source change: scripts/build.sh already executes both mandated commands; A-20, DES-023, DES-024, DES-025, and TST-016 unchanged.; usereq/docs/WORKFLOW.md and usereq/docs/REFERENCES.md unchanged: no delta under src/.; Verified: cargo test 52 passed plus 3 opt-in heavy tests; TST-016 heavy test passed; req-static-check clean.


# History

- \[0.0.2\]: https://github.com/Ogekuri/GitHub-Template-Rust/releases/tag/v0.0.2

[0.0.2]: https://github.com/Ogekuri/GitHub-Template-Rust/releases/tag/v0.0.2
