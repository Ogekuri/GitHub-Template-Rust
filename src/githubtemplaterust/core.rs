//! @file core.rs
//! @brief Core command dispatch and `githubtemplaterust` CLI runtime orchestration.
//! @details Runs the automatic online version check before argument
//!          dispatch, then routes management and configuration commands to
//!          dedicated handlers and propagates exit codes to the process
//!          boundary. Every side effect (clock, home directory, platform,
//!          process spawn, HTTPS transport, output writers) crosses the
//!          injected `Runtime` trait and the writer handles of
//!          `dispatch`, so the dispatch logic is testable without process,
//!          network, clock, or user-filestore access; `run` binds the
//!          production `SystemRuntime` and the process standard streams.
//! @satisfies PRJ-003 PRJ-004 PRJ-006 REQ-001 REQ-002 REQ-007 REQ-016 REQ-017 REQ-018 REQ-019 REQ-020 REQ-021 REQ-034 REQ-038 REQ-042 REQ-043 REQ-044 REQ-045 A-06

use std::io::{self, Write};
use std::path::PathBuf;
use std::process::Command;

use super::management::PROGRAM_NAME;
use super::version_check::{CheckEnv, FetchError, FetchTarget, HttpTransport, Transport};
use super::{config, config_render, management, version_check};

/// @brief Semantic version of the application (single version source).
/// @details Value of the `version` key of `Cargo.toml`, injected by Cargo
///          at compile time through `CARGO_PKG_VERSION`; consumed by the
///          help usage line (A-01), the version report, and the version
///          comparison of the automatic check.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// @brief Configuration CLI flags routed to the configuration subsystem (PRJ-006).
const CONFIG_FLAGS: [&str; 6] = [
    "--get",
    "--set",
    "--unset",
    "--print-raw",
    "--print",
    "--info",
];

/// @brief Injected side-effect boundary of the CLI dispatch.
/// @details Production code binds `SystemRuntime`; tests bind a fake that
///          returns a fixed clock, an isolated home directory, a simulated
///          platform, recorded command spawns, and canned HTTPS bodies, so
///          the dispatch logic runs without process, network, clock, or
///          user-filestore access.
pub trait Runtime {
    /// @brief Read the current epoch seconds.
    /// @return Epoch seconds of the check attempt.
    fn now_epoch(&self) -> i64;

    /// @brief Resolve the home directory deriving the cache and configuration paths (CTN-008).
    /// @return Home directory, or `None` when no home directory is resolvable.
    fn home_dir(&self) -> Option<PathBuf>;

    /// @brief Report whether the current platform is Linux (CTN-009, A-09).
    /// @return `true` on Linux, `false` otherwise.
    fn is_linux(&self) -> bool;

    /// @brief Spawn one management command with inherited standard streams.
    /// @param argv Exact argv of the management command.
    /// @return Exit code of the terminated child process.
    /// @exception io::Error When the child cannot spawn.
    fn run_command(&mut self, argv: &[&str]) -> io::Result<i32>;

    /// @brief GET the JSON body of one version source over HTTPS.
    /// @param target Version source to query.
    /// @return Response body text.
    /// @exception FetchError On HTTP status, timeout, transport, or payload failure.
    fn fetch(&mut self, target: FetchTarget) -> Result<String, FetchError>;
}

/// @brief Production runtime binding the process environment and the `ureq` transport.
/// @details Reads the wall clock, derives the home directory from `$HOME`
///          (falling back to the operating-system account home when
///          unset), detects the platform from the compile-time target
///          token, spawns children through `std::process::Command`, and
///          queries version sources through `HttpTransport` with the
///          `User-Agent` identity `githubtemplaterust/<version>` (A-18).
#[derive(Debug)]
pub struct SystemRuntime {
    /// @brief Blocking HTTPS transport of the version queries.
    transport: HttpTransport,
}

impl SystemRuntime {
    /// @brief Build the production runtime with the application identity.
    /// @details The transport carries the hardcoded 2-second timeout and the
    ///          `User-Agent` value `githubtemplaterust/<version>` (A-18).
    /// @return Runtime instance.
    /// @satisfies A-08 A-18 CTN-006
    pub fn new() -> Self {
        Self {
            transport: HttpTransport::new(format!("{PROGRAM_NAME}/{VERSION}")),
        }
    }
}

impl Default for SystemRuntime {
    /// @brief Build the default production runtime.
    /// @return Result of `SystemRuntime::new`.
    fn default() -> Self {
        Self::new()
    }
}

impl Runtime for SystemRuntime {
    /// @brief Read the current epoch seconds from the system clock.
    /// @return Epoch seconds.
    fn now_epoch(&self) -> i64 {
        version_check::now_epoch()
    }

    /// @brief Resolve the home directory from `$HOME`, then from the account database.
    /// @return Home directory, or `None` when neither source is available.
    fn home_dir(&self) -> Option<PathBuf> {
        match std::env::var_os("HOME") {
            Some(home) => Some(PathBuf::from(home)),
            None => std::env::home_dir(),
        }
    }

    /// @brief Report whether the compile-time target platform is Linux.
    /// @return Result of `management::is_linux`.
    fn is_linux(&self) -> bool {
        management::is_linux()
    }

    /// @brief Spawn one management command with inherited standard streams.
    /// @details Runs `argv` through `std::process::Command::status` and
    ///          returns the child exit code; a child terminated by a
    ///          signal yields `1`. Complexity: O(child lifetime).
    /// @param argv Exact argv of the management command.
    /// @return Exit code of the child, or `1` after a signal termination.
    /// @exception io::Error When the child cannot spawn.
    fn run_command(&mut self, argv: &[&str]) -> io::Result<i32> {
        let status = Command::new(argv[0]).args(&argv[1..]).status()?;
        Ok(status.code().unwrap_or(1))
    }

    /// @brief GET the JSON body of one version source over HTTPS.
    /// @param target Version source to query.
    /// @return Response body text.
    /// @exception FetchError On HTTP status, timeout, transport, or payload failure.
    fn fetch(&mut self, target: FetchTarget) -> Result<String, FetchError> {
        self.transport.fetch(target)
    }
}

/// @brief Adapter exposing one `Runtime` as the `Transport` of the version check.
/// @details Carries the pre-resolved cache path and epoch alongside the
///          runtime so one call to `check_environment` yields a complete
///          `CheckEnv` without borrowing conflicts.
struct RuntimeTransport<'a> {
    /// @brief Runtime providing the HTTPS transport.
    runtime: &'a mut dyn Runtime,
    /// @brief Cache file path derived from the runtime home directory (DES-007).
    cache_path: PathBuf,
    /// @brief Epoch seconds captured once before the check (REQ-010).
    now_epoch: i64,
}

impl RuntimeTransport<'_> {
    /// @brief Bind one runtime and capture its clock and cache path.
    /// @details An unresolvable home directory yields an empty cache path
    ///          whose best-effort writes are ignored (REQ-046). Complexity: O(1).
    /// @param runtime Runtime providing the clock, the home directory, and the transport.
    /// @return Adapter holding the runtime and the captured values.
    fn new(runtime: &mut dyn Runtime) -> RuntimeTransport<'_> {
        let cache_path = runtime
            .home_dir()
            .map(|home| version_check::cache_path(&home))
            .unwrap_or_default();
        let now_epoch = runtime.now_epoch();
        RuntimeTransport {
            runtime,
            cache_path,
            now_epoch,
        }
    }
}

impl Transport for RuntimeTransport<'_> {
    /// @brief GET the JSON body of one version source over HTTPS.
    /// @param target Version source to query.
    /// @return Response body text.
    /// @exception FetchError On HTTP status, timeout, transport, or payload failure.
    fn fetch(&mut self, target: FetchTarget) -> Result<String, FetchError> {
        self.runtime.fetch(target)
    }
}

/// @brief Assemble the side-effect environment of one version-check execution.
/// @details Reads the captured cache path and epoch from the adapter and
///          reborrows the adapter as the `Transport` of the environment.
///          Complexity: O(1).
/// @param transport Adapter owned by the caller frame.
/// @return Environment bound to `transport`.
fn check_environment<'a>(transport: &'a mut RuntimeTransport<'a>) -> CheckEnv<'a> {
    let cache_path = transport.cache_path.clone();
    let now_epoch = transport.now_epoch;
    CheckEnv {
        transport,
        cache_path,
        now_epoch,
    }
}

/// @brief Execute the gated version check, then dispatch commands.
/// @details Dispatch order: `--help` or no arguments yield the help
///          screen; `--ver` or `--version` yield the aligned three-row
///          version report fetching crates.io and GitHub with the gate
///          bypassed (REQ-002, REQ-027 to REQ-031); then `--upgrade`,
///          optionally with the `--dev` or `--develop` source modifier
///          (equivalent selectors, REQ-034) selecting the GitHub
///          development source (REQ-032, REQ-033) and the `--force`
///          auxiliary modifier forcing the full re-download and
///          reinstallation (REQ-035 to REQ-038); then `--uninstall`; then
///          the additive configuration CLI commands `--get`, `--set`,
///          `--unset`, `--print-raw`, `--print`, `--info` (PRJ-006);
///          unknown input falls back to the help screen. Non-report
///          invocations execute the gated crates.io check before dispatch
///          (REQ-007), suppressed entirely when the configuration switch
///          `version_check:disable-version-check` is enabled (REQ-043) and
///          always restored when the configuration is unreadable or missing
///          (REQ-044); `--ver` and `--version` bypass both the gate and the
///          switch (REQ-045, A-06). Existing management dispatch and
///          observable behavior are unchanged by the configuration branches
///          (REQ-016 to REQ-021). Complexity: O(argument count) plus the
///          cost of the selected handler.
/// @param args CLI arguments excluding the program name.
/// @param runtime Side-effect boundary of the dispatch.
/// @param out Writer receiving command output (stdout).
/// @param err Writer receiving diagnostics (stderr).
/// @return `Ok(code)` with the process exit code: `0` on handled dispatch,
///         the return code of the spawned `cargo` subprocess for
///         `--upgrade` or `--uninstall`, or `1` for configuration CLI
///         failures (REQ-023).
/// @exception io::Error When a writer fails.
/// @satisfies REQ-001 REQ-002 REQ-007 REQ-016 REQ-017 REQ-018 REQ-019 REQ-020 REQ-021 REQ-027 REQ-028 REQ-029 REQ-030 REQ-031 REQ-032 REQ-033 REQ-034 REQ-035 REQ-036 REQ-037 REQ-038 REQ-042 REQ-043 REQ-044 REQ-045 A-06 PRJ-006
pub fn dispatch(
    args: &[String],
    runtime: &mut dyn Runtime,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> io::Result<i32> {
    let has = |flag: &str| args.iter().any(|argument| argument == flag);
    let forced = has("--ver") || has("--version");
    if !forced {
        let disabled = runtime
            .home_dir()
            .is_some_and(|home| config::version_check_disabled(&config::config_path(&home)));
        if !disabled {
            let mut transport = RuntimeTransport::new(runtime);
            let mut environment = check_environment(&mut transport);
            version_check::run_version_check(&mut environment, VERSION, false, out)?;
        }
    }
    if args.is_empty() || (has("--help") && !forced) {
        return management::print_help(VERSION, out);
    }
    if forced {
        let mut transport = RuntimeTransport::new(runtime);
        let mut environment = check_environment(&mut transport);
        version_check::run_version_report(&mut environment, VERSION, out)?;
        return Ok(0);
    }
    if has("--upgrade") {
        return management::cmd_upgrade(
            runtime,
            has("--develop") || has("--dev"),
            has("--force"),
            out,
            err,
        );
    }
    if has("--uninstall") {
        return management::cmd_uninstall(runtime, out, err);
    }
    if CONFIG_FLAGS.iter().any(|flag| has(flag)) {
        let Some(home) = runtime.home_dir() else {
            writeln!(
                err,
                "Error: cannot resolve the home directory: $HOME is unset"
            )?;
            return Ok(1);
        };
        let config_file = config::config_path(&home);
        if has("--get") {
            return config::handle_get(args, &config_file, out, err);
        }
        if has("--set") {
            return config::handle_set(args, &config_file, out, err);
        }
        if has("--unset") {
            return config::handle_unset(args, &config_file, out, err);
        }
        if has("--print-raw") {
            return config::handle_print_raw(args, &config_file, out, err);
        }
        if has("--print") {
            return config_render::handle_print(args, &config_file, out, err);
        }
        return config_render::handle_info(args, &config_file, out, err);
    }
    management::print_help(VERSION, out)
}

/// @brief Execute the CLI with the process arguments and the real I/O boundary.
/// @details Collects the process arguments (non-UTF-8 arguments are
///          converted lossily), binds `SystemRuntime`, locks the process
///          stdout and stderr, and runs `dispatch`; an I/O failure of the
///          output writers prints `Error: <cause>` on stderr and yields
///          exit code `1`. Complexity: O(argument count) plus dispatch cost.
/// @return Process exit code.
/// @satisfies REQ-001 REQ-002 REQ-007 PRJ-003 PRJ-006
pub fn run() -> i32 {
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|argument| {
            argument
                .into_string()
                .unwrap_or_else(|raw| raw.to_string_lossy().into_owned())
        })
        .collect();
    let mut stdout = io::stdout().lock();
    let mut stderr = io::stderr().lock();
    match dispatch(&args, &mut SystemRuntime::new(), &mut stdout, &mut stderr) {
        Ok(code) => code,
        Err(error) => {
            let _ = writeln!(stderr, "Error: {error}");
            1
        }
    }
}
