#!/bin/bash
# VERSION: 0.1.0
# AUTHORS: Ogekuri

#/**
# * @file templaterust.sh
# * @brief Local-run launcher of githubtemplaterust (PRJ-002).
# * @details Resolves the repository root from the launcher location,
# *          validates the launcher base directory against the git root,
# *          validates `cargo` availability before delegation (CTN-012),
# *          and replaces the shell process with
# *          `cargo run --frozen --manifest-path <root>/Cargo.toml
# *          --bin githubtemplaterust -- <arguments>`, forwarding every
# *          user CLI argument unchanged. `--frozen` (equivalent to
# *          `--locked` plus `--offline`) pins the tracked `Cargo.lock`,
# *          which is never rewritten (CTN-013).
# * @pre The script executes inside the git repository (any working directory).
# * @post On success the process is replaced by the cargo-built CLI; on
# *       failure the exit status is non-zero with a diagnostic.
# * @satisfies PRJ-002 CTN-012 CTN-013
# */

#/**
# * @brief Enable strict error semantics for the whole launcher.
# * @details `-E` propagates ERR traps into functions and subshells; `-e`
# *          aborts on the first failing command; `-u` rejects unset
# *          variables; `-o pipefail` fails a pipeline when any stage fails.
# */
set -Eeuo pipefail

#/**
# * @brief Resolve absolute path of executing script.
# * @details Uses `readlink -f` to canonicalize all symlinks and relative
# *          components; the explicit `--` terminates option parsing so
# *          invocation paths beginning with a dash are handled.
# */
FULL_PATH=$(readlink -f -- "$0")

#/**
# * @brief Extract directory component of resolved script path.
# * @details Derived from FULL_PATH via `dirname`; used as SCRIPT_PATH base.
# */
SCRIPT_PATH=$(dirname -- "${FULL_PATH}")

#/**
# * @brief Extract filename component of resolved script path.
# * @details Derived from FULL_PATH via `basename`; available for diagnostics.
# */
SCRIPT_NAME=$(basename -- "${FULL_PATH}")

#/**
# * @brief Extract base directory.
# * @details Derived from SCRIPT_PATH via `dirname`; used as BASE_DIR base.
# *          All expansions are quoted so paths containing spaces are safe.
# */
BASE_DIR=$(dirname -- "${SCRIPT_PATH}")

###############################################################################
## @brief Resolve project root from git repository.
## @details Uses `git -C "${BASE_DIR}" rev-parse --show-toplevel` to determine
##          the canonical project root from the launcher base directory.
##          Exits non-zero with an explicit error when root detection fails.
## @satisfies PRJ-002
###############################################################################
if ! PROJECT_ROOT=$(git -C "${BASE_DIR}" rev-parse --show-toplevel 2>/dev/null); then
    echo "ERROR: Unable to determine the project root from launcher path." >&2
    exit 1
fi

###############################################################################
## @brief Validate launcher base directory against resolved git root.
## @details Prevents mixed-root execution when the script path and the git
##          root differ. Fails fast with explicit diagnostics to keep the
##          manifest resolution deterministic for the cargo delegation.
## @satisfies PRJ-002
###############################################################################
if [ "${PROJECT_ROOT}" != "${BASE_DIR}" ]; then
    echo "ERROR: Launcher base directory mismatch with git root." >&2
    echo "git root: ${PROJECT_ROOT}" >&2
    echo "launcher: ${SCRIPT_NAME}" >&2
    echo "launcher base: ${BASE_DIR}" >&2
    exit 1
fi

###############################################################################
## @brief Resolve the Cargo executable name.
## @details Stores the canonical command token used for runtime delegation.
##          The launcher requires cargo to build and run the binary target.
###############################################################################
CARGO_TOOL="cargo"

#/**
# * @brief Validate cargo availability before delegation.
# * @details Aborts non-zero with an explicit stderr diagnostic naming the
# *          missing tool when the cargo executable is not reachable on PATH.
# * @satisfies CTN-012
# */
if ! command -v "${CARGO_TOOL}" > /dev/null 2>&1; then
    echo "ERROR: Required tool not found: ${CARGO_TOOL}" >&2
    exit 1
fi

###############################################################################
## @brief Delegate CLI execution to the cargo runtime.
## @details Executes `cargo run --frozen --manifest-path <root>/Cargo.toml
##          --bin githubtemplaterust --` and forwards all user CLI arguments
##          unchanged. `--frozen` pins the locked dependency set so the
##          tracked `Cargo.lock` is never rewritten (CTN-013); the explicit
##          binary selection keeps the delegation independent of the
##          `default-run` manifest key.
## @satisfies PRJ-002 CTN-013
###############################################################################
exec "${CARGO_TOOL}" run --frozen --manifest-path "${PROJECT_ROOT}/Cargo.toml" --bin githubtemplaterust -- "$@"
