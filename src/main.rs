//! @file main.rs
//! @brief Primary binary entry of the `githubtemplaterust` long-name target.
//! @details Invokes the shared library dispatch of
//!          `githubtemplaterust::core::run` and terminates the process
//!          with the returned exit code. The short-name binary
//!          `src/bin/templaterust.rs` calls the same function, so both
//!          deployed binaries expose the identical CLI dispatch
//!          (DES-003, REQ-048, A-11).
//! @satisfies DES-003 DES-004 REQ-048

/// @brief Execute the `githubtemplaterust` CLI with the process arguments.
/// @details Delegates to `githubtemplaterust::core::run`, which runs the
///          gated online version check before argument parsing and routes
///          every command to its handler; the process never returns from
///          this function because it terminates through
///          `std::process::exit` with the dispatch exit code.
/// @return Never returns normally; the process exit status is the CLI exit code.
/// @satisfies DES-003 REQ-048
fn main() {
    std::process::exit(githubtemplaterust::core::run());
}
