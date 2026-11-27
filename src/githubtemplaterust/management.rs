//! @file management.rs
//! @brief Management commands of `githubtemplaterust`, isolated from the core dispatch logic.
//! @details Implements the verbatim help-screen rendering (REQ-001,
//!          REQ-039), the Linux-only `cargo install` upgrade and
//!          `cargo uninstall` lifecycle (CTN-009), and the manual-command
//!          fallback for non-Linux platforms (REQ-004, REQ-006, REQ-033).
//!          Every side effect (process spawn, platform detection, output)
//!          crosses the injected `Runtime` boundary and writer handles of
//!          `core`, so the command logic stays independent from the
//!          application core logic (PRJ-003, DES-005).
//! @satisfies PRJ-003 PRJ-005 DES-005 CTN-009

use std::io::{self, Write};

use super::core::Runtime;

/// @brief Canonical program name used across help text and cargo commands.
pub const PROGRAM_NAME: &str = "githubtemplaterust";

/// @brief Development source repository of the `--dev`/`--develop` upgrade variants (REQ-032).
pub const DEVELOP_REPOSITORY_URL: &str = "https://github.com/Ogekuri/GitHub-Template-Rust";

/// @brief Development branch installed by the `--dev`/`--develop` upgrade variants (REQ-032).
pub const DEVELOP_BRANCH: &str = "develop";

/// @brief Exact `cargo install` argv executed on Linux by `--upgrade`
///        without `--force` (REQ-003).
/// @details `' '.join(UPGRADE_COMMAND)` equals the literal string mandated
///          by REQ-003 and is printed verbatim as the manual command on
///          non-Linux platforms (REQ-004). Source resolves from crates.io
///          without any forcing flag (REQ-037); the forced crates.io
///          variant appends one `--force` flag (REQ-035, A-16).
pub const UPGRADE_COMMAND: [&str; 3] = ["cargo", "install", PROGRAM_NAME];

/// @brief Exact `cargo install` argv executed on Linux by
///        `--upgrade --force` (REQ-035).
/// @details `' '.join(UPGRADE_FORCE_COMMAND)` equals the literal string
///          mandated by REQ-035 and is printed verbatim as the manual
///          command on non-Linux platforms (REQ-004). The argv extends
///          `UPGRADE_COMMAND` with one `--force` flag triggering the full
///          re-download and reinstallation (A-16, REQ-037).
pub const UPGRADE_FORCE_COMMAND: [&str; 4] = ["cargo", "install", PROGRAM_NAME, "--force"];

/// @brief Exact `cargo install` argv executed on Linux by
///        `--upgrade --dev` or `--upgrade --develop` without `--force` (REQ-032).
/// @details `' '.join(UPGRADE_DEVELOP_COMMAND)` equals the literal string
///          mandated by REQ-032 and is printed verbatim as the manual
///          command on non-Linux platforms (REQ-033). Source resolves from
///          the head of the GitHub `develop` branch without any forcing
///          flag (REQ-037); the forced develop variant appends one
///          `--force` flag (REQ-036, A-16).
pub const UPGRADE_DEVELOP_COMMAND: [&str; 6] = [
    "cargo",
    "install",
    "--git",
    DEVELOP_REPOSITORY_URL,
    "--branch",
    DEVELOP_BRANCH,
];

/// @brief Exact `cargo install` argv executed on Linux by
///        `--upgrade --dev --force` or `--upgrade --develop --force` (REQ-036).
/// @details `' '.join(UPGRADE_DEVELOP_FORCE_COMMAND)` equals the literal
///          string mandated by REQ-036 and is printed verbatim as the
///          manual command on non-Linux platforms (REQ-033). The argv
///          extends `UPGRADE_DEVELOP_COMMAND` with one `--force` flag
///          placed after `install` (A-16, REQ-037).
pub const UPGRADE_DEVELOP_FORCE_COMMAND: [&str; 7] = [
    "cargo",
    "install",
    "--force",
    "--git",
    DEVELOP_REPOSITORY_URL,
    "--branch",
    DEVELOP_BRANCH,
];

/// @brief Exact `cargo uninstall` argv executed on Linux by `--uninstall` (REQ-005).
/// @details `' '.join(UNINSTALL_COMMAND)` equals the literal string
///          mandated by REQ-005 and is printed verbatim as the manual
///          command on non-Linux platforms (REQ-006).
pub const UNINSTALL_COMMAND: [&str; 3] = ["cargo", "uninstall", PROGRAM_NAME];

/// @brief Flag column width keeping help-screen lines aligned (REQ-001 template).
/// @details Equals the character count of the longest listed flag
///          (`--uninstall`, 11 characters).
const FLAG_COLUMN_WIDTH: usize = 11;

/// @brief Report whether the current operating system is Linux.
/// @details Compares the compile-time `std::env::consts::OS` target token
///          against `linux` (A-09); all other platforms take the
///          manual-command branch of the upgrade and uninstall commands.
/// @return `true` on Linux, `false` otherwise.
/// @satisfies A-09 CTN-009
/// @note The dispatch layer reaches this predicate through
///       `Runtime::is_linux` so tests can simulate a non-Linux platform.
pub fn is_linux() -> bool {
    std::env::consts::OS == "linux"
}

/// @brief Render one aligned help-screen entry line.
/// @details Pads the flag column to `FLAG_COLUMN_WIDTH` characters, then
///          appends the dash separator and the description, matching the
///          REQ-001 template alignment byte for byte. Complexity: O(n).
/// @param flag Command or option flag (for example `--upgrade`).
/// @param description Description text placed after the dash.
/// @return Line shaped `  <flag padded to 10> - <description>`.
/// @satisfies REQ-001 REQ-039
pub fn help_entry(flag: &str, description: &str) -> String {
    format!("  {flag:<FLAG_COLUMN_WIDTH$} - {description}")
}

/// @brief Render the full help screen text (REQ-001 template).
/// @details The literal `(x.y.z)` slot of the template receives the
///          installed version (A-01); the `Management Commands:` section
///          lists every management command, the `Configuration Commands:`
///          section lists every configuration command (A-02, REQ-039), and
///          the `Options:` section documents the `--dev` and `--develop`
///          source modifiers and the `--force` modifier of `--upgrade`
///          (REQ-034). Complexity: O(1).
/// @param version Installed version in `x.y.z` format.
/// @return Help text without trailing newline; the caller prints it.
/// @satisfies REQ-001 REQ-039 A-01 A-02
pub fn build_help_text(version: &str) -> String {
    let management_entries = [
        help_entry(
            "--upgrade",
            "Reinstall githubtemplaterust on Linux; print manual command elsewhere.",
        ),
        help_entry(
            "--uninstall",
            "Uninstall githubtemplaterust on Linux; print manual command elsewhere.",
        ),
        help_entry("--ver", "Print the githubtemplaterust version."),
        help_entry("--version", "Print the githubtemplaterust version."),
        help_entry("--help", "Print the full help screen."),
    ];
    let configuration_entries = [
        help_entry("--get", "Print the value at Path as one JSON document."),
        help_entry(
            "--set",
            "Parse Value into the schema type and persist it at Path.",
        ),
        help_entry(
            "--unset",
            "Restore Path to its schema default and persist atomically.",
        ),
        help_entry(
            "--print",
            "Print current values as a box-drawing tree, whole schema or at Path.",
        ),
        help_entry(
            "--info",
            "Print parameter documentation with defaults, constraints, and examples.",
        ),
        help_entry(
            "--print-raw",
            "Print the exact bytes of the configuration JSON file.",
        ),
    ];
    let option_entries = [
        help_entry(
            "--dev",
            "With --upgrade: install from the GitHub development source (alias of --develop).",
        ),
        help_entry(
            "--develop",
            "With --upgrade: install from the GitHub development source.",
        ),
        help_entry(
            "--force",
            "With --upgrade: force full re-download and reinstallation.",
        ),
    ];
    let mut lines = vec![format!(
        "Usage: {PROGRAM_NAME} [command] [options] ({version})"
    )];
    lines.push(String::new());
    lines.push("Management Commands:".to_owned());
    lines.extend(management_entries);
    lines.push(String::new());
    lines.push("Configuration Commands:".to_owned());
    lines.extend(configuration_entries);
    lines.push(String::new());
    lines.push("Options:".to_owned());
    lines.extend(option_entries);
    lines.join("\n")
}

/// @brief Select the exact upgrade argv for the requested variant.
/// @details Mapping mandated by the SRS: `(false, false)` yields
///          `UPGRADE_COMMAND` (REQ-003); `(false, true)` yields
///          `UPGRADE_FORCE_COMMAND` (REQ-035, A-16); `(true, false)` yields
///          `UPGRADE_DEVELOP_COMMAND` (REQ-032); `(true, true)` yields
///          `UPGRADE_DEVELOP_FORCE_COMMAND` (REQ-036, A-16). The forcing
///          behavior applies only to the `--force` variants; the
///          non-forced variants run their upgrading argv without any
///          additional forcing flag (REQ-037). Complexity: O(1).
/// @param develop `true` selects the GitHub development source; `--dev`
///        and `--develop` reach this selector as equivalent flags (REQ-034).
/// @param force `true` selects the forced reinstallation variant.
/// @return Exact argv of the requested upgrade variant.
/// @satisfies REQ-003 REQ-032 REQ-034 REQ-035 REQ-036 REQ-037 A-16
pub fn upgrade_command(develop: bool, force: bool) -> &'static [&'static str] {
    match (develop, force) {
        (true, false) => &UPGRADE_DEVELOP_COMMAND,
        (true, true) => &UPGRADE_DEVELOP_FORCE_COMMAND,
        (false, true) => &UPGRADE_FORCE_COMMAND,
        (false, false) => &UPGRADE_COMMAND,
    }
}

/// @brief Print the full help screen to the output writer.
/// @param version Installed version in `x.y.z` format.
/// @param out Writer receiving the help screen plus one trailing newline.
/// @return Process exit code: always `0`.
/// @exception io::Error When the writer fails.
/// @satisfies REQ-001 PRJ-005
pub fn print_help(version: &str, out: &mut dyn Write) -> io::Result<i32> {
    writeln!(out, "{}", build_help_text(version))?;
    Ok(0)
}

/// @brief Render the non-Linux manual fallback of one management command.
/// @details Two lines: the warning naming the flag, then the exact manual
///          command of the requested variant (REQ-004, REQ-006, REQ-033).
/// @param flag Management flag that was requested (`--upgrade` or `--uninstall`).
/// @param command Exact argv whose space-joined form is printed as manual command.
/// @return Warning line and manual-command line, each newline-terminated.
fn manual_fallback(flag: &str, command: &[&str]) -> String {
    format!(
        "WARNING: {flag} executes automatically on Linux only.\nRun manually: {}\n",
        command.join(" ")
    )
}

/// @brief Upgrade the installed binary through `cargo install` on Linux.
/// @details On Linux the exact argv selected by `develop` and `force`
///          executes as a child process with inherited standard streams
///          and its exit code propagates (REQ-003, REQ-032, REQ-035,
///          REQ-036). On any other platform no process spawns; a warning
///          plus the matching manual command print instead (REQ-004,
///          REQ-033). An unspawnable `cargo` binary yields a stderr
///          diagnostic and exit code `1`.
/// @param runtime Side-effect boundary providing platform detection and process spawn.
/// @param develop `true` selects the GitHub development source (`--upgrade --dev`
///        or `--upgrade --develop`, REQ-034).
/// @param force `true` selects the forced full re-download and reinstallation variant.
/// @param out Writer receiving the manual fallback on non-Linux platforms.
/// @param err Writer receiving the spawn diagnostic.
/// @return `0` on manual fallback or successful child process; otherwise
///         the child exit code, or `1` when the child cannot spawn.
/// @exception io::Error When a writer fails.
/// @satisfies REQ-003 REQ-004 REQ-032 REQ-033 REQ-034 REQ-035 REQ-036 REQ-037 CTN-009
pub fn cmd_upgrade(
    runtime: &mut dyn Runtime,
    develop: bool,
    force: bool,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> io::Result<i32> {
    let command = upgrade_command(develop, force);
    run_management_command(runtime, "--upgrade", command, out, err)
}

/// @brief Uninstall the binary through `cargo uninstall` on Linux.
/// @details On Linux the exact `UNINSTALL_COMMAND` argv executes as a
///          child process with inherited standard streams and its exit
///          code propagates (REQ-005). On any other platform no process
///          spawns; a warning plus the manual command print instead
///          (REQ-006). An unspawnable `cargo` binary yields a stderr
///          diagnostic and exit code `1`.
/// @param runtime Side-effect boundary providing platform detection and process spawn.
/// @param out Writer receiving the manual fallback on non-Linux platforms.
/// @param err Writer receiving the spawn diagnostic.
/// @return `0` on manual fallback or successful child process; otherwise
///         the child exit code, or `1` when the child cannot spawn.
/// @exception io::Error When a writer fails.
/// @satisfies REQ-005 REQ-006 CTN-009
pub fn cmd_uninstall(
    runtime: &mut dyn Runtime,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> io::Result<i32> {
    run_management_command(runtime, "--uninstall", &UNINSTALL_COMMAND, out, err)
}

/// @brief Execute one management command through the platform gate.
/// @details Shared worker of `cmd_upgrade` and `cmd_uninstall`: non-Linux
///          platforms print the manual fallback and return `0`; Linux
///          spawns the argv through `Runtime::run_command` and propagates
///          its exit code. A spawn failure prints `Error: <cause>` on the
///          error writer and yields `1`.
/// @param runtime Side-effect boundary providing platform detection and process spawn.
/// @param flag Management flag named in the fallback warning.
/// @param command Exact argv spawned on Linux.
/// @param out Writer receiving the manual fallback on non-Linux platforms.
/// @param err Writer receiving the spawn diagnostic.
/// @return `0` on manual fallback or successful child process; otherwise
///         the child exit code, or `1` when the child cannot spawn.
/// @exception io::Error When a writer fails.
/// @satisfies REQ-004 REQ-006 CTN-009
fn run_management_command(
    runtime: &mut dyn Runtime,
    flag: &str,
    command: &[&str],
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> io::Result<i32> {
    if !runtime.is_linux() {
        out.write_all(manual_fallback(flag, command).as_bytes())?;
        return Ok(0);
    }
    match runtime.run_command(command) {
        Ok(code) => Ok(code),
        Err(error) => {
            writeln!(err, "Error: cannot execute {}: {error}", command[0])?;
            Ok(1)
        }
    }
}
