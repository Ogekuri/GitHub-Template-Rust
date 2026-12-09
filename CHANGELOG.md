# Changelog

## [0.1.3](https://github.com/Ogekuri/GitHub-Template-Rust/compare/v0.1.0..v0.1.3) - 2026-12-09
### ⛰️  Features
- Add static check to scripts/pre-release-check.sh script.

### 🐛  Bug Fixes
- pass ShellCheck gate and guard rm -rf operand [useReq] *(pre-release-check)*
  ShellCheck 0.11 flagged the six indirectly invoked functions of
  scripts/pre-release-check.sh (SC2329: the on_exit trap handler, its
  cleanup_and_verify callee, and the run_check phase arguments) because
  the terminating exit discards argument-reference tracking, plus SC2115
  on the unguarded rm -rf operand; the release gate aborted with
  ERROR: ShellCheck validation failed. in the shell-script-syntax phase.
  Added targeted disable directives with justification comments, applied
  the ${var:?} expansion guards, documented the guard in the cleanup
  @details, and added a DES-029 reproducer test asserting a clean
  ShellCheck pass on every tracked script (61 tests pass; the full
  pre-release check exits 0 with the repository left clean).

### 🚜  Changes
- keep script on disk and print per-string verification evidence [useReq] *(rename-me.sh)*
  SRS: DES-069 drops the self-removal mandate; new DES-105..DES-109
  mandate per-source evidence lines, script retention, and the final
  /req-change removal message with the exact change-request text.
  Script: verify_residuals unchanged; new print_verification_evidence
  prints one OK line per active source string; the final block
  instructs manual removal via /req-change (skill req-change); the
  self-removal branch is removed.
  Tests: tests/rename_me.rs aligns to TST-033/TST-034 (retained script
  byte-equality, content-scan exclusion) and adds the TST-044 output
  contract assertions.
- rename launcher script to githubtemplaterust.sh [useReq] *(launcher)*
  PRJ-002, CTN-003: rename scripts/templaterust.sh to scripts/githubtemplaterust.sh; update the @file tag and the recovery diagnostic to the long-name path.
  CTN-013: mandate the long-name binary delegation cargo run --frozen --bin githubtemplaterust.
  scripts/rename-me.sh stays unchanged and keeps working: the generic deepest-first rename (DES-065, DES-066) instantiates the launcher to the program long-name path; TST-033/TST-034 assert scripts/<program>.sh.
  TST-029 launcher references updated; README.md, REQUIREMENTS.md and WORKFLOW.md aligned.
  Verification: cargo test 60 passed, 0 failed, 4 ignored; cargo geiger reports zero first-party findings.

## [0.1.0](https://github.com/Ogekuri/GitHub-Template-Rust/releases/tag/v0.1.0) - 2026-11-30
### ⛰️  Features
- mandate README chapter TODOs and unwrap line-wrapped paragraphs [useReq] *(readme)*
  REQUIREMENTS.md: add DES-091..DES-099 mandating the README.md per-chapter TODO lines with their current placement and instructions, DES-100 mandating no unnecessary line-wrap breaks, and TST-040/TST-041 verification procedures.; README.md: join the six line-wrapped paragraphs (CAUTION blockquote, description block, two version-report notes, upgrade-variants, uninstall) into single lines; all TODO lines unchanged.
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
- feed cargo publish the crates.io OIDC token [useReq] *(release)*
  The publish-crates-io job ran cargo publish without any credential and
  failed on crates.io with 'error: no token found' (exit code 101).
  add rust-lang/crates-io-auth-action@v1 (Node24 runtime) to the
  publish-crates-io job; it exchanges the GitHub OIDC token granted by
  id-token: write for a short-lived crates.io token (DES-015, DES-017)
  pass the exchanged token to cargo publish --locked through the
  CARGO_REGISTRY_TOKEN environment variable (DES-017)
  add reproducer test test_release_workflow_publish_exchanges_oidc_token
  failing before the fix and passing after it (DES-016, DES-017)
  extend the TST-012 action pin contract with the new action pin
- Update .gitignore file.
- prefetch locked deps before the frozen run in templaterust.sh [useReq] *(launcher)*
  `scripts/templaterust.sh` aborted with exit 101 (`no matching package named ... found`) on a cargo home without the Cargo.lock dependencies, because `cargo run --frozen` resolves offline (PRJ-002).; Add an offline `cargo fetch --frozen` probe and one `cargo fetch --locked` download when the cache is incomplete; Cargo.lock is never rewritten (CTN-013).; When the prefetch is impossible, print the recovery command on stderr and exit 1; stdout stays the exact CLI output (REQ-016, REQ-021, REQ-023).; Tests: recovery-path reproducer plus opt-in fresh-cache download reproducer (TST-029).; Docs: README launcher description.

### 🚜  Changes
- enforce rounded table style for all printed tables [useReq] *(config_render)*
  Generalize DES-053 to every table the program prints with the full
  glyph palette: 11 base glyphs and 6 separator glyphs. Add DES-102
  forbidding color or font mandates on table cell content and record
  A-23 scoping the table style away from the plain --ver report.
  Update TST-024 accordingly. Extend the TABLE_GLYPHS whitelist from
  15 to 17 glyphs (adds the double-line separator glyphs) and refresh
  format_table documentation. Full Rust test suite green: 60 passed,
  0 failed, 4 opt-in heavy sandbox tests ignored.
- keep tracked dist/ build artifacts across cleanup [useReq] *(scripts)*
  DES-089/DES-090 reversed: dist/ holds tracked build artifacts.
  SRS: A-20, DES-089, DES-090, TST-022, TST-039 updated to keep the
  .gitignore negation rules !dist/ and !dist/**/* and preserve dist/.
  scripts/clean.sh preserves dist/ (tracked artifacts) instead of removing it.; scripts/build.sh docblocks updated: the build itself resets dist/ (DES-078).; tests: dist tracked contract (gitignore + ls-files), clean.sh sandbox
  preserved-dist assertions, build double-run dist residue, env_clear
  isolation fixes for ambient BASH_ENV in launcher and pre-release
  failing-tool tests.
  README tooling section updated accordingly.
- rework --upgrade argv variants and add --dev alias [useReq] *(upgrade)*
  REQ-003: --upgrade now runs `cargo install githubtemplaterust` (no --force).; REQ-032/REQ-036: develop variants run `cargo install [--force] --git
  https://github.com/Ogekuri/GitHub-Template-Rust --branch develop`.
  REQ-034: --dev accepted as alias of --develop; help and README document it.; management.rs: four argv constants and 4-way upgrade_command selection.; core.rs: dispatch maps --dev and --develop to the same source selector.; Tests updated to the mandated argvs (60 passed, 0 failed).
- persist only non-default configuration values [useReq] *(config)*
  Store sparse configuration state: prune_default_values removes
  schema-default members and emptied sections before validation and the
  atomic write (REQ-049..REQ-051, DES-101); --set of a default value now
  removes the member. Bootstrap writes an empty JSON object (REQ-052),
  validation accepts absent schema members while rejecting unknown ones
  (REQ-053), and --get resolves stored overrides or schema defaults
  (REQ-016). Requirements, workflow, references, and tests updated
  (TST-042).
- BREAKING CHANGE: rename release-npm.yml to release-cargo.yml [useReq] *(workflows)*
  Rename the crates.io release workflow file to release-cargo.yml (DES-016),
  keeping OIDC Trusted Publishing (DES-017: id-token: write at workflow and
  publish-crates-io job level, tokenless cargo publish --locked, master gate).
  Propagate the new path across the SRS (A-15, CTN-010, DES-002, DES-009,
  DES-015, DES-016, DES-041, DES-067, DES-084, TST-012/015/020/021/038),
  rename-me.sh publish-workflow pre-pass (DES-067), build.sh doc comment,
  README.md release section, and the 5 workflow-contract test fixtures.
  Verified: cargo test 58 passed / 0 failed (4 opt-in ignored); req-static-check
  clean. The crates.io trusted publisher must declare workflow release-cargo.yml.
- derive installed-version expectations from VERSION constant [useReq] *(tests)*
  Add TST-036/TST-037: unit tests derive every installed-version
  expectation from the compiled VERSION constant and express gate-mocked
  crates.io release versions relative to it, because .galias.conf
  (DES-070..073) owns release version-number management across tracked
  files. Replaces hard-coded 0.1.0/0.0.1 literals that broke the report,
  cache-gate, and disable-version-check suites after galias bumps.
- align DES-022 with cargo package --no-verify [useReq] *(requirements)*
  DES-022 now mandates `cargo build --release` and `cargo package --no-verify`; cargo rejects `--release` for the package subcommand.; No source change: scripts/build.sh already executes both mandated commands; A-20, DES-023, DES-024, DES-025, and TST-016 unchanged.; usereq/docs/WORKFLOW.md and usereq/docs/REFERENCES.md unchanged: no delta under src/.; Verified: cargo test 52 passed plus 3 opt-in heavy tests; TST-016 heavy test passed; req-static-check clean.

### 📚  Documentation
- Update README.md file.
- Update README.md file.


# History

- \[0.1.0\]: https://github.com/Ogekuri/GitHub-Template-Rust/releases/tag/v0.1.0
- \[0.1.3\]: https://github.com/Ogekuri/GitHub-Template-Rust/releases/tag/v0.1.3

[0.1.0]: https://github.com/Ogekuri/GitHub-Template-Rust/releases/tag/v0.1.0
[0.1.3]: https://github.com/Ogekuri/GitHub-Template-Rust/compare/v0.1.0..v0.1.3
