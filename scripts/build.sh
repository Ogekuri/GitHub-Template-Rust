#!/bin/bash
# VERSION: 0.0.6
# AUTHORS: Ogekuri

#/**
# * @file build.sh
# * @brief Reproducible pre-built distribution packager for githubtemplaterust.
# * @details Validates the mandatory toolchain (`git`, `cargo`, `tar`,
# *          `sha256sum`, DES-021, DES-074), restores the canonical pre-build
# *          startup state by delegating to `scripts/clean.sh` (DES-051,
# *          DES-052), removes every stale generated `*.crate` artifact from
# *          `target/package/` while preserving every other file (DES-023),
# *          runs the project-native build procedure from the repository root:
# *          `cargo build --release` for the release binaries and `cargo
# *          package --no-verify` for the distributable `.crate` archive
# *          (DES-022, A-20), verifies that at least one `.crate` file was
# *          produced (DES-024), and assembles the GitHub distribution
# *          directory `dist/`: the bundle archive
# *          `githubtemplaterust-<version>-<triple>.tar.gz` holding
# *          `bin/githubtemplaterust`, `bin/templaterust`, `README.md`, and
# *          `LICENSE` (DES-077, DES-078), the unmodified `.crate` copy
# *          (DES-079), and the `SHA256SUMS` checksum file (DES-080). The
# *          release workflow (`.github/workflows/release-cargo.yml`) executes
# *          this script in its `build` job and attaches every `dist/` file
# *          to the GitHub release (DES-084 to DES-088).
# *          `cargo package` receives no `--release` flag because the
# *          option does not exist for the packaging command (cargo
# *          rejects it with `unexpected argument '--release' found`); the
# *          release profile applies to the compiled binaries only, and
# *          `--no-verify` performs no compilation, so the `.crate` content
# *          is profile-independent.
# *          The bundle staging directory lives under `target/` and is
# *          removed after archiving, so `dist/` holds regular distributable
# *          files only (DES-081). No temporary build output is left
# *          anywhere else. No destructive git command is executed (CTN-011).
# * @pre The script executes inside the git repository (any working directory).
# * @post On success `dist/` holds exactly the bundle archive, the `.crate`
# *       archive, and `SHA256SUMS`, while `target/` holds the Cargo build
# *       output; on failure the exit status is non-zero.
# * @satisfies PRJ-007 DES-020 DES-021 DES-022 DES-023 DES-024 DES-025
# *            DES-051 DES-052 DES-074 DES-075 DES-076 DES-077 DES-078
# *            DES-079 DES-080 DES-081 DES-082 CTN-011 A-20 A-21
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
# * @details Requires `git`, `cargo`, `tar`, and `sha256sum`; aborts non-zero
# *          naming the first missing tool before any build action runs.
# *          `tar` creates the bundle archive and `sha256sum` writes the
# *          checksum file of the distribution directory.
# * @satisfies DES-021 DES-074
# */
for build_tool in git cargo tar sha256sum; do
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
# *          from the identical generated-path state (DES-052). The `dist/`
# *          distribution directory holds tracked artifacts (DES-089,
# *          DES-090), so the cleanup preserves it and this build resets the
# *          directory contents itself before the fresh assembly (DES-078).
# *          A failing cleanup aborts the build non-zero before any build
# *          action.
# * @satisfies DES-051 DES-052
# */
if ! bash "${SCRIPT_DIR}/clean.sh"; then
    echo "ERROR: Pre-build cleanup failed: scripts/clean.sh" >&2
    exit 1
fi

#/**
# * @brief Force the canonical in-repository Cargo target directory.
# * @details Overrides any inherited `CARGO_TARGET_DIR` so every Cargo
# *          artifact lands under `<root>/target/` (A-20), which is also the
# *          location verified below; the distribution output is assembled
# *          into `<root>/dist/` (PRJ-007).
# */
export CARGO_TARGET_DIR="${PROJECT_ROOT}/target"
TARGET_DIR="${PROJECT_ROOT}/target"
PACKAGE_DIR="${TARGET_DIR}/package"
DIST_DIR="${PROJECT_ROOT}/dist"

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
# * @brief Resolve the Rust host target triple.
# * @details Reads the `host:` field of `cargo -vV` (A-21) through `sed -n`
# *          with option termination; aborts non-zero when `cargo -vV` fails
# *          or when the field is absent or empty, so the bundle archive name
# *          is never built from an empty triple. Complexity: O(1).
# * @satisfies DES-075
# */
if ! TARGET_TRIPLE=$(cargo -vV | sed -n 's/^host: //p'); then
    echo "ERROR: Unable to query the Rust host target triple: 'cargo -vV' failed." >&2
    exit 1
fi
if [ -z "${TARGET_TRIPLE}" ]; then
    echo "ERROR: Unable to determine the Rust host target triple: 'cargo -vV' lacks a host field." >&2
    exit 1
fi

#/**
# * @brief Select the crate archive and derive the distribution version.
# * @details Picks the byte-order-first `.crate` file of `target/package/`
# *          (exactly one after the cleanup and the stale-artifact removal)
# *          and strips the `<program>-` prefix and the `.crate` suffix, so
# *          the bundle archive and the crate archive share one version
# *          string (DES-076). Aborts non-zero when the derived version is
# *          not a dotted numeric version. Complexity: O(number of crates).
# * @satisfies DES-076
# */
mapfile -t CRATE_FILES < <(
    find "${PACKAGE_DIR}" -maxdepth 1 -type f -name '*.crate' | LC_ALL=C sort
)
CRATE_PATH="${CRATE_FILES[0]}"
CRATE_NAME=$(basename -- "${CRATE_PATH}")
PACKAGE_VERSION="${CRATE_NAME#githubtemplaterust-}"
PACKAGE_VERSION="${PACKAGE_VERSION%.crate}"
VERSION_PATTERN='^[0-9]+\.[0-9]+\.[0-9]+([-.+][0-9A-Za-z.-]+)*$'
if ! [[ "${PACKAGE_VERSION}" =~ ${VERSION_PATTERN} ]]; then
    echo "ERROR: Unable to derive the distribution version from the crate archive name: ${CRATE_NAME}" >&2
    exit 1
fi

#/**
# * @brief Stage the bundle directory under target/.
# * @details Recreates `target/dist-stage/<bundle>/` from scratch and
# *          populates `bin/` with the two release binaries (mode 0755,
# *          each one validated to exist first) plus `README.md` and
# *          `LICENSE` copied from the repository root (DES-077). Staging
# *          under `target/` keeps `dist/` free of subdirectories (DES-081).
# *          Complexity: O(size of the bundled files).
# * @satisfies DES-077 DES-081
# */
BUNDLE_NAME="githubtemplaterust-${PACKAGE_VERSION}-${TARGET_TRIPLE}"
STAGE_DIR="${TARGET_DIR}/dist-stage"
BUNDLE_DIR="${STAGE_DIR}/${BUNDLE_NAME}"
rm -rf -- "${STAGE_DIR}"
mkdir -p -- "${BUNDLE_DIR}/bin"
for bundle_binary in githubtemplaterust templaterust; do
    if [ ! -f "${TARGET_DIR}/release/${bundle_binary}" ]; then
        echo "ERROR: Release binary missing: target/release/${bundle_binary}" >&2
        exit 1
    fi
    cp -- "${TARGET_DIR}/release/${bundle_binary}" "${BUNDLE_DIR}/bin/${bundle_binary}"
    chmod 0755 "${BUNDLE_DIR}/bin/${bundle_binary}"
done
cp -- "${PROJECT_ROOT}/README.md" "${BUNDLE_DIR}/README.md"
cp -- "${PROJECT_ROOT}/LICENSE" "${BUNDLE_DIR}/LICENSE"

#/**
# * @brief Assemble the distribution directory dist/.
# * @details Recreates `dist/` from scratch by removing the previous
# *          distribution output in-place (DES-078), refreshing the tracked
# *          `dist/` artifacts of DES-089 and DES-090, then creates the gzip
# *          bundle archive from the staged directory through `tar -czf`
# *          with `-C` so the archive root is `<bundle>/` (DES-078), copies
# *          the crate archive
# *          unmodified (DES-079), and removes the staging directory so no
# *          temporary output survives. Complexity: O(size of the bundle).
# * @satisfies DES-078 DES-079 DES-081
# */
rm -rf -- "${DIST_DIR}"
mkdir -p -- "${DIST_DIR}"
tar -czf "${DIST_DIR}/${BUNDLE_NAME}.tar.gz" -C "${STAGE_DIR}" "${BUNDLE_NAME}"
cp -- "${CRATE_PATH}" "${DIST_DIR}/${CRATE_NAME}"
rm -rf -- "${STAGE_DIR}"

#/**
# * @brief Write the checksum file dist/SHA256SUMS.
# * @details Emits one `sha256sum`-format line (`<hash>  <filename>`) per
# *          regular file directly under `dist/`, excluding `SHA256SUMS`
# *          itself, in filename byte order (`LC_ALL=C sort -z`); each sum is
# *          computed from inside `dist/` so the line names the bare file
# *          (DES-080). Complexity: O(size of the distribution files).
# * @satisfies DES-080
# */
CHECKSUM_FILE="${DIST_DIR}/SHA256SUMS"
: > "${CHECKSUM_FILE}"
while IFS= read -r -d '' dist_name; do
    (cd -- "${DIST_DIR}" && sha256sum -- "${dist_name}") >> "${CHECKSUM_FILE}"
done < <(
    find "${DIST_DIR}" -maxdepth 1 -type f ! -name 'SHA256SUMS' -printf '%f\0' | LC_ALL=C sort -z
)

#/**
# * @brief Verify the assembled distribution artifacts.
# * @details Aborts non-zero when the bundle archive, the crate copy, or the
# *          checksum file is absent or empty, when `dist/` holds anything
# *          but exactly three entries, or when the bundle archive listing
# *          (`tar -tzf`, exact line match) lacks a staged binary entry
# *          (DES-081, DES-082); a failed or empty assembly is never
# *          presented as successful.
# * @satisfies DES-081 DES-082
# */
for dist_artifact in "${DIST_DIR}/${BUNDLE_NAME}.tar.gz" "${DIST_DIR}/${CRATE_NAME}" "${CHECKSUM_FILE}"; do
    if [ ! -s "${dist_artifact}" ]; then
        echo "ERROR: Distribution verification failed: missing or empty artifact: ${dist_artifact#"${PROJECT_ROOT}"/}" >&2
        exit 1
    fi
done
DIST_COUNT=$(find "${DIST_DIR}" -mindepth 1 -maxdepth 1 | wc -l)
if [ "${DIST_COUNT}" -ne 3 ]; then
    echo "ERROR: Distribution verification failed: expected exactly 3 entries in dist/, found ${DIST_COUNT}." >&2
    exit 1
fi
BUNDLE_LISTING=$(tar -tzf "${DIST_DIR}/${BUNDLE_NAME}.tar.gz")
for bundle_entry in "${BUNDLE_NAME}/bin/githubtemplaterust" "${BUNDLE_NAME}/bin/templaterust"; do
    if ! grep -Fxq -- "${bundle_entry}" <<< "${BUNDLE_LISTING}"; then
        echo "ERROR: Distribution verification failed: bundle archive lacks ${bundle_entry}." >&2
        exit 1
    fi
done

#/**
# * @brief Print the artifact summary and terminate successfully.
# * @details Lists every file found in `dist/` (DES-025) after reporting the
# *          distribution version and the host triple; the bundle archive,
# *          the crate archive, and the checksum file remain in place as the
# *          build output consumed by the release workflow.
# * @satisfies DES-025
# */
echo "==> [BUILD] distribution version: ${PACKAGE_VERSION} (host: ${TARGET_TRIPLE})"
echo "==> [BUILD] artifacts in dist/:"
find "${DIST_DIR}" -maxdepth 1 -type f | LC_ALL=C sort
echo "==> [BUILD] build completed successfully."
exit 0
