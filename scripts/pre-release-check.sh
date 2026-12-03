#!/bin/bash
# VERSION: 0.1.2
# AUTHORS: Ogekuri

#/**
# * @file pre-release-check.sh
# * @brief Authoritative release-readiness verifier for githubtemplaterust.
# * @details Executes, fail-fast, every check applicable to this project:
# *          toolchain validation, the pre-flight static source verification
# *          through the `cli-usereq` program resolved on `PATH`, tracked
# *          shell-script syntax validation (`bash -n`, plus ShellCheck when
# *          installed), Rust type-checking
# *          of all targets (`cargo check --all-targets`), the complete
# *          `cargo test` suite, a complete out-of-tree release build into
# *          a temporary directory (`cargo build --release` plus
# *          `cargo package` with its verification build), and structural
# *          validation of the produced artifacts (readable gzip `.crate`
# *          archive and release binaries). Every cargo invocation uses the
# *          toolchain target-directory override so no build artifact lands
# *          inside the repository tree (DES-032) and `--locked` so the
# *          tracked `Cargo.lock` is never rewritten. A trap-based cleanup
# *          removes every execution-generated path on success and on any
# *          failure (DES-034), then verifies that the final repository
# *          state equals the pre-execution baseline (DES-037). Termination
# *          is non-zero when any check fails or when cleanup or integrity
# *          verification fails; cleanup never masks the original outcome
# *          (DES-035). No destructive git command is ever executed
# *          (CTN-011).
# * @pre The script executes inside the git repository (any working directory).
# * @post On success the repository is exactly as clean as before the run and
# *       no build artifact remains; on failure the exit status is non-zero.
# * @satisfies PRJ-008 DES-026 DES-027 DES-028 DES-029 DES-030 DES-031 DES-032
# *            DES-033 DES-034 DES-035 DES-036 DES-037 DES-038 DES-039
# *            DES-103 DES-104 CTN-011
# */

#/**
# * @brief Enable strict error and trap semantics for the whole verification.
# * @details `-E` propagates ERR traps into functions and subshells; `-e`
# *          aborts on the first failing command (fail-fast); `-u` rejects
# *          unset variables; `-o pipefail` fails pipelines on any failing
# *          stage. No `|| true` or exit-code suppression is used anywhere.
# * @satisfies DES-026 DES-027
# */
set -Eeuo pipefail

#/**
# * @brief Resolve the repository root independently of the invocation cwd.
# * @details Canonicalizes the script path with `readlink -f` and resolves
# *          the git toplevel via `git -C ... rev-parse --show-toplevel`,
# *          then enters it so every later check runs from the root. All
# *          expansions are quoted so paths containing spaces are safe.
# * @satisfies DES-026
# */
FULL_PATH=$(readlink -f -- "$0")
SCRIPT_DIR=$(dirname -- "${FULL_PATH}")
if ! PROJECT_ROOT=$(git -C "${SCRIPT_DIR}" rev-parse --show-toplevel 2>/dev/null); then
    echo "ERROR: Unable to determine the project root." >&2
    exit 1
fi
cd -- "${PROJECT_ROOT}"
echo "==> [PREFLIGHT] project root: ${PROJECT_ROOT}"

#/**
# * @brief Validate the mandatory toolchain before running any check.
# * @details Requires `git` and `cargo`; `bash` availability is implicit
# *          because this script runs under bash. A missing tool aborts the
# *          run before the baseline is captured, with a named diagnostic.
# * @satisfies DES-028
# */
for check_tool in git cargo; do
    if ! command -v "${check_tool}" > /dev/null 2>&1; then
        echo "ERROR: Required tool not found: ${check_tool}" >&2
        exit 1
    fi
done

#/**
# * @brief Create the run-scoped temporary work area outside the repository.
# * @details `mktemp -d` allocates a unique directory under the system
# *          temporary area; it hosts the git-status baseline, the current
# *          and final status snapshots, and the out-of-tree build output,
# *          so no check writes artifacts into the repository tree. Removed
# *          by the EXIT trap.
# * @satisfies DES-032 DES-034
# */
TMP_WORK_DIR=$(mktemp -d)
BASELINE_FILE="${TMP_WORK_DIR}/status-baseline.txt"
CURRENT_FILE="${TMP_WORK_DIR}/status-current.txt"
FINAL_FILE="${TMP_WORK_DIR}/status-final.txt"
BUILD_OUT_DIR="${TMP_WORK_DIR}/target"
mkdir -p "${BUILD_OUT_DIR}"

#/**
# * @brief Install trap-based exit and signal handling.
# * @details `on_exit` preserves the original exit status, runs the cleanup
# *          and integrity verification, forces exit status 1 when cleanup
# *          fails (without ever masking a non-zero original status), prints
# *          the final summary (DES-038), and exits. `SIGINT`, `SIGTERM`,
# *          and `SIGHUP` are mapped to conventional exit statuses so
# *          interruptions still trigger the EXIT trap and full cleanup.
# * @satisfies DES-034 DES-035 DES-038
# */
# Invoked only indirectly as the EXIT trap handler (DES-034); ShellCheck
# cannot track a trap-name reference once the script carries a terminating
# exit, so the SC2329 false positive is disabled here.
# shellcheck disable=SC2329
on_exit() {
    local exit_code=$?
    trap - EXIT
    if cleanup_and_verify; then
        :
    else
        exit_code=1
    fi
    if [ "${exit_code}" -eq 0 ]; then
        echo "==> [SUMMARY] all pre-release checks passed; repository left clean."
    else
        echo "==> [SUMMARY] pre-release verification FAILED (see ERROR diagnostics above)." >&2
    fi
    exit "${exit_code}"
}
trap on_exit EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
trap 'exit 129' HUP

#/**
# * @brief Route every cargo invocation into the out-of-tree target directory.
# * @details The toolchain target-directory override (DES-032): every build,
# *          check, test, and packaging artifact lands under the temporary
# *          work area instead of the repository tree.
# */
export CARGO_TARGET_DIR="${BUILD_OUT_DIR}"

#/**
# * @brief Capture the pre-execution repository state baseline.
# * @details Stores the full `git status --porcelain --ignored` output
# *          (tracked modifications, staged entries, untracked and ignored
# *          entries alike) so cleanup can distinguish run-generated paths
# *          from pre-existing content and the final integrity verification
# *          can require exact equality with the post-cleanup state.
# * @satisfies DES-036 DES-037
# */
if ! git -C "${PROJECT_ROOT}" -c core.quotepath=false status --porcelain --ignored > "${BASELINE_FILE}"; then
    echo "ERROR: Unable to capture the pre-execution repository baseline." >&2
    exit 1
fi

#/**
# * @brief Execute one named verification phase with fail-fast semantics.
# * @details Prints a phase banner, executes the given command with all
# *          remaining arguments, and on non-zero exit prints an explicit
# *          `ERROR:` diagnostic naming the failed check and exits 1; the
# *          EXIT trap then performs cleanup while preserving the failure.
# * @param[in] check_name $1: stable check identifier used in diagnostics.
# * @param[in] check_command $2..: command argv executed verbatim.
# * @satisfies DES-027 DES-038
# */
run_check() {
    local check_name="$1"
    shift
    echo "==> [CHECK] ${check_name}"
    if ! "$@"; then
        echo "ERROR: pre-release check failed: ${check_name}" >&2
        exit 1
    fi
}

#/**
# * @brief Execute the pre-flight static source verification via `cli-usereq`.
# * @details Requires the `cli-usereq` program on `PATH`; a missing program is
# *          a failed check with a diagnostic naming the tool (DES-104).
# *          Invokes the mandated argv `cli-usereq static-check --prj-base
# *          <project base>` with standard output redirected to `/dev/null`
# *          so verbose tool output never reaches the console (DES-103);
# *          standard error is preserved so tool diagnostics remain visible.
# *          `<project base>` is the repository root resolved at startup
# *          independently of the invocation directory (DES-026). The tool
# *          exit status propagates to the caller; any non-zero status is a
# *          failed check (DES-104) handled fail-fast by `run_check`
# *          (DES-027) before every build verification (DES-039).
# * @return Status 0 when the static verification passes; status 1 when the
# *         `cli-usereq` program is missing from `PATH` or the verification
# *         reports any finding.
# * @satisfies DES-039 DES-103 DES-104
# */
# Invoked only indirectly as a run_check phase argument (DES-027, DES-039);
# ShellCheck cannot track the argument reference (SC2329); directive
# required.
# shellcheck disable=SC2329
run_static_source_check() {
    if ! command -v cli-usereq > /dev/null 2>&1; then
        echo "ERROR: Required tool not found: cli-usereq" >&2
        return 1
    fi
    cli-usereq static-check --prj-base "${PROJECT_ROOT}" > /dev/null
}

#/**
# * @brief Validate syntax of every tracked shell script.
# * @details Enumerates tracked `*.sh` files via `git ls-files` and runs
# *          `bash -n` on each; runs ShellCheck on the same set only when
# *          the `shellcheck` binary is installed. Every sub-check reports
# *          its own diagnostic and returns non-zero on failure; the check
# *          is never silently skipped for tracked scripts.
# * @return Status 0 when all validations pass; status 1 naming the failing
# *         script otherwise.
# * @satisfies DES-029
# */
# Invoked only indirectly as a run_check phase argument (DES-029);
# ShellCheck cannot track the argument reference (SC2329); directive
# required.
# shellcheck disable=SC2329
run_shell_syntax_checks() {
    local tracked_scripts script_file
    if ! tracked_scripts=$(git -C "${PROJECT_ROOT}" ls-files '*.sh'); then
        echo "ERROR: unable to enumerate tracked shell scripts." >&2
        return 1
    fi
    while IFS= read -r script_file; do
        [ -z "${script_file}" ] && continue
        if ! bash -n "${PROJECT_ROOT}/${script_file}"; then
            echo "ERROR: bash syntax validation failed: ${script_file}" >&2
            return 1
        fi
        echo "==> [OK] bash -n ${script_file}"
    done <<< "${tracked_scripts}"
    if command -v shellcheck > /dev/null 2>&1; then
        local shell_targets=()
        while IFS= read -r script_file; do
            [ -z "${script_file}" ] && continue
            shell_targets+=("${PROJECT_ROOT}/${script_file}")
        done <<< "${tracked_scripts}"
        if ! shellcheck "${shell_targets[@]}"; then
            echo "ERROR: ShellCheck validation failed." >&2
            return 1
        fi
        echo "==> [OK] shellcheck validation passed."
    else
        echo "==> [SKIP] shellcheck not installed; bash -n syntax validation already passed."
    fi
    return 0
}

#/**
# * @brief Remove every execution-generated path, then verify integrity.
# * @details Snapshots the current `git status --porcelain --ignored`
# *          output and removes exactly the untracked (`??`) and ignored
# *          (`!!`) entries absent from the pre-execution baseline, so only
# *          run-generated paths are deleted and pre-existing user content,
# *          tracked files, and staged entries are never touched (DES-036).
# *          The removal operand carries `:?` guards so an empty project
# *          root or entry path can never expand to `/`.
# *          Then it requires the final repository status to equal the
# *          baseline and removes the system temporary work area. Returns
# *          non-zero when any removal fails or the final state differs;
# *          callers compose this with the original exit status instead of
# *          masking it (DES-035).
# * @return Status 0 when cleanup and integrity verification succeed;
# *         status 1 otherwise.
# * @satisfies DES-034 DES-035 DES-036 DES-037
# */
# Invoked only indirectly from the on_exit trap handler (DES-034);
# ShellCheck cannot track the reference (SC2329); directive required.
# shellcheck disable=SC2329
cleanup_and_verify() {
    local cleanup_rc=0
    local entry entry_path
    if ! git -C "${PROJECT_ROOT}" -c core.quotepath=false status --porcelain --ignored > "${CURRENT_FILE}"; then
        echo "ERROR: unable to compute the repository status during cleanup." >&2
        return 1
    fi
    while IFS= read -r entry || [ -n "${entry}" ]; do
        case "${entry}" in
            '?? '*|'!! '*) ;;
            *) continue ;;
        esac
        entry_path="${entry:3}"
        if grep -Fxq -- "${entry}" "${BASELINE_FILE}"; then
            continue
        fi
        if [ -e "${PROJECT_ROOT}/${entry_path}" ] || [ -L "${PROJECT_ROOT}/${entry_path}" ]; then
            echo "==> [CLEANUP] removing generated path: ${entry_path}"
            rm -rf -- "${PROJECT_ROOT:?}/${entry_path:?}" || cleanup_rc=1
        fi
    done < "${CURRENT_FILE}"
    if ! git -C "${PROJECT_ROOT}" -c core.quotepath=false status --porcelain --ignored > "${FINAL_FILE}"; then
        echo "ERROR: unable to compute the final repository status." >&2
        return 1
    fi
    if ! cmp -s "${BASELINE_FILE}" "${FINAL_FILE}"; then
        {
            echo "ERROR: repository integrity verification failed: final state differs from the pre-execution baseline."
            echo "--- pre-execution baseline ---"
            diff "${BASELINE_FILE}" "${FINAL_FILE}" || true
        } >&2
        cleanup_rc=1
    else
        echo "==> [OK] repository integrity verified: no generated artifacts or modifications remain."
    fi
    rm -rf -- "${TMP_WORK_DIR}" || cleanup_rc=1
    return "${cleanup_rc}"
}

#/**
# * @brief Execute the complete out-of-tree release build.
# * @details Runs `cargo build --release --locked` for the release binaries
# *          and `cargo package --locked --allow-dirty` for the distributable
# *          `.crate` archive, both targeting the temporary output directory
# *          (DES-032). `cargo package` keeps its verification build so the
# *          packaged crate is proven to compile standalone; `--allow-dirty`
# *          lets the verification run on a developer working tree and
# *          `--locked` guarantees that the tracked `Cargo.lock` is never
# *          rewritten.
# * @return Status 0 when both commands succeed; the cargo exit status otherwise.
# * @satisfies DES-032
# */
# Invoked only indirectly as a run_check phase argument (DES-032);
# ShellCheck cannot track the argument reference (SC2329); directive
# required.
# shellcheck disable=SC2329
run_out_of_tree_build() {
    cargo build --release --locked
    cargo package --locked --allow-dirty
}

#/**
# * @brief Validate the structure of the out-of-tree release artifacts.
# * @details Requires at least one `.crate` file in the build output
# *          `package/` directory and the two release binaries in its
# *          `release/` directory; verifies every `.crate` is a readable
# *          gzip archive holding at least one tar member and every binary
# *          is an executable, non-empty file carrying the ELF magic number
# *          on Linux. Exits non-zero naming the first invalid artifact.
# * @return Status 0 when all artifacts are valid; status 1 otherwise.
# * @satisfies DES-033
# */
# Invoked only indirectly as a run_check phase argument (DES-033);
# ShellCheck cannot track the argument reference (SC2329); directive
# required.
# shellcheck disable=SC2329
validate_artifacts() {
    local package_dir="${BUILD_OUT_DIR}/package"
    local release_dir="${BUILD_OUT_DIR}/release"
    local artifact_tool
    for artifact_tool in gzip tar od; do
        if ! command -v "${artifact_tool}" > /dev/null 2>&1; then
            echo "ERROR: artifact validation failed: required tool not found: ${artifact_tool}" >&2
            return 1
        fi
    done
    local crate_file crate_count=0
    while IFS= read -r -d '' crate_file; do
        crate_count=$((crate_count + 1))
        if ! gzip -t -- "${crate_file}" > /dev/null 2>&1; then
            echo "ERROR: artifact validation failed: unreadable gzip crate archive ${crate_file}" >&2
            return 1
        fi
        if [ -z "$(tar -tzf "${crate_file}" 2>/dev/null | head -n 1)" ]; then
            echo "ERROR: artifact validation failed: empty crate archive ${crate_file}" >&2
            return 1
        fi
        echo "==> [OK] crate archive valid: ${crate_file}"
    done < <(find "${package_dir}" -maxdepth 1 -type f -name '*.crate' -print0)
    if [ "${crate_count}" -lt 1 ]; then
        echo "ERROR: artifact validation failed: missing .crate file in ${package_dir}" >&2
        return 1
    fi
    local binary magic_bytes
    for binary in githubtemplaterust templaterust; do
        if [ ! -x "${release_dir}/${binary}" ] || [ ! -s "${release_dir}/${binary}" ]; then
            echo "ERROR: artifact validation failed: missing or empty release binary ${release_dir}/${binary}" >&2
            return 1
        fi
        if [ "$(uname -s)" = "Linux" ]; then
            magic_bytes=$(head -c 4 "${release_dir}/${binary}" | od -An -tx1 | tr -d ' \n')
            if [ "${magic_bytes}" != "7f454c46" ]; then
                echo "ERROR: artifact validation failed: release binary is not an ELF image ${release_dir}/${binary}" >&2
                return 1
            fi
        fi
        echo "==> [OK] release binary valid: ${release_dir}/${binary}"
    done
    return 0
}

#/**
# * @brief Run the pre-flight static source-check phase.
# * @details Executes the `cli-usereq` static verification of the repository
# *          sources as the first verification phase, in the initial part of
# *          the script and before every build verification; a missing
# *          `cli-usereq` program or a failed verification aborts the whole
# *          run with a diagnostic naming the failed check.
# * @satisfies DES-027 DES-039 DES-103 DES-104
# */
run_check "static-source-check" run_static_source_check

#/**
# * @brief Run the shell-script syntax phase.
# * @details `bash -n` on every tracked shell script; ShellCheck added when
# *          installed. Any failure aborts the whole verification.
# * @satisfies DES-029
# */
run_check "shell-script-syntax" run_shell_syntax_checks

#/**
# * @brief Run the Rust type-check phase.
# * @details Type-checks every library, binary, test, and benchmark target
# *          with `cargo check --all-targets --locked`; a non-zero status is
# *          a failed check.
# * @satisfies DES-030
# */
run_check "rust-type-check" cargo check --all-targets --locked

#/**
# * @brief Run the complete unit-test suite phase.
# * @details Executes the project-defined test command `cargo test --locked`
# *          (full suite, no selection); any failing test aborts the run.
# * @satisfies DES-031
# */
run_check "unit-test-suite" cargo test --locked

#/**
# * @brief Run the complete out-of-tree build phase.
# * @details Builds the release binaries and the verified crate package into
# *          the temporary work area; no artifact lands inside the
# *          repository tree.
# * @satisfies DES-032
# */
run_check "full-out-of-tree-build" run_out_of_tree_build

#/**
# * @brief Run the release-artifact structural validation phase.
# * @details Validates that the out-of-tree build produced a readable gzip
# *          `.crate` archive and the two release binaries; any missing or
# *          corrupt artifact fails the run.
# * @satisfies DES-033
# */
run_check "release-artifact-validation" validate_artifacts

exit 0
