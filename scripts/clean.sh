#!/bin/bash
# VERSION: 0.0.5
# AUTHORS: Ogekuri

#/**
# * @file clean.sh
# * @brief Execution-artifact cleaner for githubtemplaterust.
# * @details Removes every repository-internal execution-generated
# *          temporary artifact of the Cargo toolchain and of coverage runs:
# *          every `target/` directory at any depth (DES-046), the coverage
# *          raw data files `*.profraw` (DES-047), and the coverage report
# *          files `lcov.info`, `cobertura.xml`, and `tarpaulin-report.html`
# *          (DES-048). The `dist/` distribution directory is preserved
# *          because it holds the tracked distribution artifacts
# *          (DES-089, DES-090). Tracked files, untracked
# *          user files, and `$HOME` application data (version-check cache,
# *          configuration) are never touched, and no destructive git
# *          command is executed (DES-050, CTN-011). The cleanup is
# *          idempotent: absent targets are a successful no-op (DES-049),
# *          so `scripts/build.sh` delegates the pre-build cleanup to this
# *          script (DES-051) and two consecutive builds start from the
# *          identical generated-path state (DES-052).
# * @pre The script executes inside the git repository (any working directory).
# * @post On success no execution-generated temporary artifact remains in
# *       the repository tree; on failure the exit status is non-zero.
# * @satisfies PRJ-009 DES-044 DES-045 DES-046 DES-047 DES-048 DES-049
# *            DES-050 DES-090 CTN-011
# */

#/**
# * @brief Enable strict error semantics for the whole cleanup process.
# * @details `-E` propagates ERR traps into functions and subshells; `-e`
# *          aborts on the first failing command; `-u` rejects unset
# *          variables; `-o pipefail` fails a pipeline when any stage
# *          fails. No `|| true` or exit-code suppression is used anywhere.
# * @satisfies DES-049
# */
set -Eeuo pipefail

#/**
# * @brief Resolve the absolute path of the executing script.
# * @details Canonicalizes all symlinks and relative components via
# *          `readlink -f`; the explicit `--` terminates option parsing.
# *          All expansions are quoted so paths containing spaces are safe.
# * @satisfies DES-044
# */
FULL_PATH=$(readlink -f -- "$0")
SCRIPT_DIR=$(dirname -- "${FULL_PATH}")

#/**
# * @brief Resolve and enter the repository root.
# * @details Uses `git -C "${SCRIPT_DIR}" rev-parse --show-toplevel` so the
# *          cleanup works from any working directory; fails fast with an
# *          explicit diagnostic when root detection fails. The explicit
# *          `if !` guard prevents `set -e` from aborting before the
# *          diagnostic is printed.
# * @satisfies DES-044
# */
if ! PROJECT_ROOT=$(git -C "${SCRIPT_DIR}" rev-parse --show-toplevel 2>/dev/null); then
    echo "ERROR: Unable to determine the project root." >&2
    exit 1
fi
cd -- "${PROJECT_ROOT}"
echo "==> [CLEAN] project root: ${PROJECT_ROOT}"

#/**
# * @brief Validate the mandatory clean toolchain.
# * @details Requires `git` (root resolution and tracked-content guard);
# *          `find` and `rm` are covered by the POSIX toolchain implicit
# *          in any bash environment. A missing tool aborts before any
# *          removal with a named diagnostic.
# * @satisfies DES-045
# */
for clean_tool in git find rm; do
    if ! command -v "${clean_tool}" > /dev/null 2>&1; then
        echo "ERROR: Required tool not found: ${clean_tool}" >&2
        exit 1
    fi
done

#/**
# * @brief Counters of the cleanup summary (DES-049).
# * @details `CLEAN_REMOVED` counts removed generated paths;
# *          `CLEAN_PRESERVED` counts generated paths kept because they
# *          hold tracked content (DES-050).
# */
CLEAN_REMOVED=0
CLEAN_PRESERVED=0

#/**
# * @brief Report whether a repository path holds tracked content.
# * @details `git ls-files -- <path>` lists the tracked files under the
# *          path; a non-empty listing means the path carries tracked
# *          content that the cleanup must never delete (DES-050).
# * @param[in] path $1: repository-relative path to inspect.
# * @return Status 0 when tracked content exists; status 1 otherwise.
# * @satisfies DES-050
# */
has_tracked_content() {
    local path="$1"
    [ -n "$(git -C "${PROJECT_ROOT}" ls-files -- "${path}")" ]
}

#/**
# * @brief Remove one generated path when present, preserving tracked content.
# * @details Absent targets are a successful no-op (idempotency); a target
# *          holding tracked files is preserved with a log line (DES-050);
# *          a failing `rm -rf` aborts the run non-zero with a diagnostic
# *          naming the target. Every handled target is logged (DES-049).
# * @param[in] target $1: absolute path of the generated artifact.
# * @param[in] label $2: category label of the artifact.
# * @satisfies DES-049 DES-050
# */
remove_target() {
    local target="$1"
    local label="$2"
    local relative
    if [ ! -e "${target}" ] && [ ! -L "${target}" ]; then
        return 0
    fi
    relative="${target#"${PROJECT_ROOT}"/}"
    if has_tracked_content "${relative}"; then
        echo "==> [CLEAN] preserved, holds tracked content: ${relative}"
        CLEAN_PRESERVED=$((CLEAN_PRESERVED + 1))
        return 0
    fi
    if ! rm -rf -- "${target}"; then
        echo "ERROR: Unable to remove generated path: ${target}" >&2
        exit 1
    fi
    echo "==> [CLEAN] removed ${label}: ${relative}"
    CLEAN_REMOVED=$((CLEAN_REMOVED + 1))
}

#/**
# * @brief Remove every `target/` directory at any depth (DES-046).
# * @details `find` matches directories named `target` and prunes their
# *          subtree so no nested duplicate is listed; `.git` is pruned so
# *          the repository metadata is never traversed or removed. The
# *          whole inventory is collected before the first removal, so the
# *          traversal is never disturbed by deletion. A missing `target/`
# *          directory is a successful no-op.
# * @satisfies DES-046 DES-049
# */
TARGET_DIRS=()
mapfile -d '' -t TARGET_DIRS < <(
    find . -name .git -prune -o -type d -name target -prune -print0
)
if [ "${#TARGET_DIRS[@]}" -eq 0 ]; then
    echo "==> [CLEAN] none found: Cargo target directories"
fi
for clean_target_dir in "${TARGET_DIRS[@]}"; do
    remove_target "${PROJECT_ROOT}/${clean_target_dir#./}" "Cargo target directory"
done

#/**
# * @brief Preserve the distribution directory `dist/` at the repository root (DES-090).
# * @details `dist/` holds the tracked distribution artifacts of the
# *          repository (DES-089), so the cleanup never removes it: the
# *          directory is reported as preserved when present, and a missing
# *          directory is a successful no-op (DES-049). `scripts/build.sh`
# *          resets and regenerates the directory contents on every run
# *          (DES-052, DES-078).
# * @satisfies DES-089 DES-090 DES-049
# */
if [ -e "${PROJECT_ROOT}/dist" ] || [ -L "${PROJECT_ROOT}/dist" ]; then
    echo "==> [CLEAN] preserved: distribution directory dist/ holds the tracked distribution artifacts (DES-090)"
else
    echo "==> [CLEAN] none found: distribution directory"
fi

#/**
# * @brief Remove the coverage raw data files (DES-047).
# * @details Targets every `*.profraw` file under the repository root,
# *          excluding `.git`; absent files are a successful no-op.
# * @satisfies DES-047 DES-049
# */
PROFRAW_FILES=()
mapfile -d '' -t PROFRAW_FILES < <(
    find . -name .git -prune -o -type f -name '*.profraw' -print0
)
if [ "${#PROFRAW_FILES[@]}" -eq 0 ]; then
    echo "==> [CLEAN] none found: coverage raw data files"
fi
for clean_profraw in "${PROFRAW_FILES[@]}"; do
    remove_target "${PROJECT_ROOT}/${clean_profraw#./}" "coverage raw data file"
done

#/**
# * @brief Remove the coverage report files (DES-048).
# * @details Targets `lcov.info`, `cobertura.xml`, and
# *          `tarpaulin-report.html` under the repository root, excluding
# *          `.git`; absent files are a successful no-op.
# * @satisfies DES-048 DES-049
# */
REPORT_FILES=()
mapfile -d '' -t REPORT_FILES < <(
    find . -name .git -prune -o -type f \
        \( -name lcov.info -o -name cobertura.xml -o -name tarpaulin-report.html \) \
        -print0
)
if [ "${#REPORT_FILES[@]}" -eq 0 ]; then
    echo "==> [CLEAN] none found: coverage report files"
fi
for clean_report in "${REPORT_FILES[@]}"; do
    remove_target "${PROJECT_ROOT}/${clean_report#./}" "coverage report file"
done

#/**
# * @brief Print the cleanup summary and terminate successfully.
# * @details Reports the removed and preserved counts (DES-049); `$HOME`
# *          application data (version-check cache, configuration) is
# *          intentionally outside the cleanup scope (DES-050).
# * @satisfies DES-049 DES-050
# */
echo "==> [CLEAN] summary: removed ${CLEAN_REMOVED} generated path(s); preserved ${CLEAN_PRESERVED} path(s) holding tracked content."
echo "==> [CLEAN] done: tracked files, untracked user files, and \$HOME application data untouched."
exit 0
