#!/bin/bash
# VERSION: 0.1.0
# AUTHORS: Ogekuri

#/**
# * @file build.sh
# * @brief Reproducible release-packaging builder for githubtemplaterust.
# * @details Validates the mandatory toolchain (`git`, `cargo`, DES-021),
# *          restores the canonical pre-build startup state by delegating
# *          to `scripts/clean.sh` (DES-051, DES-052), removes every stale
# *          generated `*.crate` artifact from `target/package/` while
# *          preserving every other file (DES-023), runs the project-native
# *          build procedure from the repository root: `cargo build
# *          --release` for the release binaries and `cargo package
# *          --no-verify` for the distributable `.crate` archive
# *          (DES-022, A-20), verifies that at least one `.crate` file was
# *          produced (DES-024), and prints an artifact summary (DES-025).
# *          `cargo package` receives no `--release` flag because the
# *          option does not exist for the packaging command (cargo
# *          rejects it with `unexpected argument '--release' found`); the
# *          release profile applies to the compiled binaries only, and
# *          `--no-verify` performs no compilation, so the `.crate` content
# *          is profile-independent.
# *          No temporary build output is left anywhere else. The release
# *          workflow (`.github/workflows/release-npm.yml`) never executes
# *          this script (DES-043).
# * @pre The script executes inside the git repository (any working directory).
# * @post On success `target/package/` holds exactly the fresh `.crate`
# *       and `target/release/` the release binaries; on failure the exit
# *       status is non-zero.
# * @satisfies PRJ-007 DES-020 DES-021 DES-022 DES-023 DES-024 DES-025
# *            DES-051 DES-052 CTN-011 A-20
# */

#/**
# * @brief Enable strict error semantics for the whole build process.
# * @details `-E` propagates ERR traps into functions and subshells; `-e`
# *          aborts on the first failing command; `-u` rejects unset
# *          variables; `-o pipefail` fails a pipeline when any stage fails.
# *          No `|| true` or exit-code suppression is used anywhere.
# * @satisfies DES-021 DES-024
# */
set -Eeuo pipefail

#/**
# * @brief Resolve the absolute path of the executing script.
# * @details Canonicalizes all symlinks and relative components via
# *          `readlink -f`; the explicit `--` terminates option parsing.
# *          All expansions are quoted so paths containing spaces are safe.
# * @satisfies DES-020
# */
FULL_PATH=$(readlink -f -- "$0")
SCRIPT_DIR=$(dirname -- "${FULL_PATH}")

#/**
# * @brief Resolve and enter the repository root.
# * @details Uses `git -C "${SCRIPT_DIR}" rev-parse --show-toplevel` so the
# *          build works from any working directory; fails fast with an
# *          explicit diagnostic when root detection fails. The explicit
# *          `if !` guard prevents `set -e` from aborting before the
# *          diagnostic is printed.
# * @satisfies DES-020
# */
if ! PROJECT_ROOT=$(git -C "${SCRIPT_DIR}" rev-parse --show-toplevel 2>/dev/null); then
    echo "ERROR: Unable to determine the project root." >&2
    exit 1
fi
cd -- "${PROJECT_ROOT}"
echo "==> [BUILD] project root: ${PROJECT_ROOT}"

#/**
# * @brief Validate the mandatory build toolchain.
# * @details Requires `git` and `cargo`; aborts non-zero naming the first
# *          missing tool before any build action runs.
# * @satisfies DES-021
# */
for build_tool in git cargo; do
    if ! command -v "${build_tool}" > /dev/null 2>&1; then
        echo "ERROR: Required tool not found: ${build_tool}" >&2
        exit 1
    fi
done

#/**
# * @brief Restore the canonical pre-build startup state via scripts/clean.sh.
# * @details Delegates the repository cleanup to the dedicated script so the
# *          build never starts from a stale `target/` tree or from stale
# *          coverage artifacts; delegating to the single cleanup
# *          implementation guarantees that two consecutive builds execute
# *          from the identical generated-path state (DES-052). A failing
# *          cleanup aborts the build non-zero before any build action.
# * @satisfies DES-051 DES-052
# */
if ! bash "${SCRIPT_DIR}/clean.sh"; then
    echo "ERROR: Pre-build cleanup failed: scripts/clean.sh" >&2
    exit 1
fi

#/**
# * @brief Force the canonical in-repository Cargo target directory.
# * @details Overrides any inherited `CARGO_TARGET_DIR` so every artifact
# *          lands under `<root>/target/` (PRJ-007, A-20), which is also the
# *          location verified and summarized below.
# */
export CARGO_TARGET_DIR="${PROJECT_ROOT}/target"
TARGET_DIR="${PROJECT_ROOT}/target"
PACKAGE_DIR="${TARGET_DIR}/package"

#/**
# * @brief Remove stale generated crate archives from target/package/.
# * @details Deletes every first-level `*.crate` file of any version so
# *          stale builds never accumulate, printing each removed path;
# *          every other pre-existing file or directory is preserved. A
# *          missing `target/package/` directory is not an error and is
# *          created by the packaging step.
# * @satisfies DES-023
# */
if [ -d "${PACKAGE_DIR}" ]; then
    find "${PACKAGE_DIR}" -maxdepth 1 -type f -name '*.crate' -print -delete
fi

#/**
# * @brief Build the release binaries with the project-native procedure.
# * @details Runs `cargo build --release` from the repository root,
# *          producing `target/release/githubtemplaterust` and
# *          `target/release/templaterust`. A failing command aborts the
# *          script via `set -e`.
# * @satisfies DES-022
# */
cargo build --release

#/**
# * @brief Package the distributable crate archive.
# * @details Runs `cargo package --no-verify` from the repository root,
# *          producing `target/package/githubtemplaterust-<version>.crate`
# *          (A-20); `--no-verify` skips the verification build because the
# *          release binaries were built by the previous step. See the file
# *          header for the rationale behind the absent `--release` flag.
# * @satisfies DES-022
# */
cargo package --no-verify

#/**
# * @brief Verify that the packaging produced at least one crate archive.
# * @details Counts first-level `*.crate` files in `target/package/`; aborts
# *          non-zero when the count is zero so a failed or empty build is
# *          never presented as successful.
# * @satisfies DES-024
# */
CRATE_COUNT=$(find "${PACKAGE_DIR}" -maxdepth 1 -type f -name '*.crate' | wc -l)
if [ "${CRATE_COUNT}" -lt 1 ]; then
    echo "ERROR: Build verification failed: expected at least one .crate file in target/package/." >&2
    exit 1
fi

#/**
# * @brief Print the artifact summary and terminate successfully.
# * @details Lists every file found in `target/package/` and in
# *          `target/release/`; the freshly generated crate archive and
# *          release binaries remain in place as the build output.
# * @satisfies DES-025
# */
echo "==> [BUILD] artifacts in target/package/:"
find "${PACKAGE_DIR}" -maxdepth 1 -type f | LC_ALL=C sort
echo "==> [BUILD] artifacts in target/release/:"
find "${TARGET_DIR}/release" -maxdepth 1 -type f | LC_ALL=C sort
echo "==> [BUILD] build completed successfully."
exit 0
