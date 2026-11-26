//! @file version_check.rs
//! @brief Online new-version check and dual-source version report executed before CLI argument parsing.
//! @details Queries the crates.io JSON API with the hardcoded 2-second
//!          timeout (CTN-006) for the gated availability check, throttled
//!          through an idle-time JSON cache under `$HOME` (DES-007,
//!          CTN-007), and renders the aligned three-row report (`--ver`)
//!          fetching both crates.io and the GitHub releases API (REQ-027
//!          to REQ-031). Notifications use the hardcoded ANSI colors of
//!          the embedded internal color JSON document
//!          (`colors::notification_colors`, REQ-026, REQ-040). Success
//!          refreshes the cache with the 3600-second idle-delay; any
//!          failure backs off 86400 seconds (REQ-011). Cache persistence
//!          is best effort (REQ-046) and every call returns normally so
//!          the caller continues with argument parsing (A-06). Every
//!          side effect (HTTPS transport, cache file, output writer, clock)
//!          is injected, so the check logic is testable without network,
//!          clock, or user-filestore access.
//! @satisfies PRJ-004 DES-006 DES-007 DES-008 REQ-007 REQ-008 REQ-009 REQ-010 REQ-011 REQ-012 REQ-013 REQ-014 REQ-015 REQ-026 REQ-027 REQ-028 REQ-029 REQ-030 REQ-031 REQ-046 REQ-047 CTN-006 CTN-007 CTN-008 A-03 A-04 A-05 A-06 A-07 A-18 A-19

use std::fmt;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{Map, Value};

use super::colors;
use super::management::PROGRAM_NAME;

/// @brief crates.io JSON API endpoint returning the latest published
///        version metadata of the crate (REQ-009, REQ-028).
pub const CRATES_IO_ENDPOINT: &str = "https://crates.io/api/v1/crates/githubtemplaterust";

/// @brief GitHub API endpoint returning the latest release metadata; source
///        of the report `Latest @ GitHub` row (REQ-029).
pub const GITHUB_RELEASES_ENDPOINT: &str =
    "https://api.github.com/repos/Ogekuri/GitHub-Template-Rust/releases/latest";

/// @brief HTTP(S) request timeout in seconds, hardcoded (CTN-006).
pub const HTTP_TIMEOUT_SECONDS: u64 = 2;

/// @brief Idle-delay in seconds after every successful check (CTN-007, A-04).
pub const IDLE_DELAY_SUCCESS_SECONDS: i64 = 3600;

/// @brief Idle-delay in seconds after any failed check (CTN-007, A-05).
pub const IDLE_DELAY_FAILURE_SECONDS: i64 = 86400;

/// @brief Cache file location relative to `$HOME` (DES-007).
/// @details Path segments `.cache`, `githubtemplaterust`,
///          `check_version_idle-time.json` (A-03 stable file name).
pub const CACHE_RELATIVE_PATH: [&str; 3] = [".cache", PROGRAM_NAME, "check_version_idle-time.json"];

/// @brief Cache JSON field holding the epoch seconds of the last check attempt (REQ-010, A-03).
pub const CACHE_FIELD_LAST_CHECK_EPOCH: &str = "last_check_epoch";

/// @brief Cache JSON field holding the human-readable UTC time of the last check attempt (REQ-010, A-03).
pub const CACHE_FIELD_LAST_CHECK_HUMAN: &str = "last_check_human";

/// @brief Cache JSON field holding the epoch seconds at which the next check is permitted (REQ-010, A-03).
pub const CACHE_FIELD_IDLE_TIME_EPOCH: &str = "idle_time_epoch";

/// @brief Cache JSON field holding the human-readable UTC time of the next permitted check (REQ-010, A-03).
pub const CACHE_FIELD_IDLE_TIME_HUMAN: &str = "idle_time_human";

/// @brief ANSI SGR reset suffix closing colored notifications.
/// @details Notification prefix colors come from the hardcoded embedded
///          color JSON document (`colors::notification_colors`, REQ-026);
///          only the reset suffix stays local.
pub const ANSI_RESET: &str = "\u{1b}[0m";

/// @brief Report row label for the installed version (REQ-027).
pub const REPORT_LABEL_INSTALLED: &str = "Current Installed";

/// @brief Report row label for the crates.io latest version (REQ-027).
pub const REPORT_LABEL_CRATES_IO: &str = "Latest @ crates.io";

/// @brief Report row label for the GitHub latest release version (REQ-027).
pub const REPORT_LABEL_GITHUB: &str = "Latest @ GitHub";

/// @brief Label pad width keeping report version columns aligned (REQ-027).
/// @details Equals the character count of the longest report label
///          `Latest @ crates.io` (18 characters, A-19).
pub const REPORT_LABEL_WIDTH: usize = 18;

/// @brief Placeholder replacing the version of a failed report source
///        before the reason suffix is appended (REQ-030).
pub const REPORT_UNKNOWN: &str = "unknown";

/// @brief Version source selectable for an HTTPS query.
/// @details Each variant binds one hardcoded endpoint, one `Accept`
///          header, and one report row label.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FetchTarget {
    /// @brief crates.io JSON API of the crate (REQ-009, REQ-028).
    CratesIo,
    /// @brief GitHub releases API of the development repository (REQ-029).
    GitHub,
}

impl FetchTarget {
    /// @brief Hardcoded HTTPS endpoint of the version source.
    /// @param self Version source.
    /// @return Endpoint URL string.
    /// @satisfies REQ-009 REQ-029
    pub const fn endpoint(self) -> &'static str {
        match self {
            FetchTarget::CratesIo => CRATES_IO_ENDPOINT,
            FetchTarget::GitHub => GITHUB_RELEASES_ENDPOINT,
        }
    }

    /// @brief `Accept` header value sent to the version source.
    /// @param self Version source.
    /// @return Media type string (`application/json` or `application/vnd.github+json`).
    pub const fn accept(self) -> &'static str {
        match self {
            FetchTarget::CratesIo => "application/json",
            FetchTarget::GitHub => "application/vnd.github+json",
        }
    }

    /// @brief Human-readable source name used in failure notes (REQ-030).
    /// @param self Version source.
    /// @return Source name string (`crates.io` or `GitHub`).
    pub const fn source_name(self) -> &'static str {
        match self {
            FetchTarget::CratesIo => "crates.io",
            FetchTarget::GitHub => "GitHub",
        }
    }
}

/// @brief Failure classification of one version-source query.
/// @details Each variant renders through `Display` into the `<reason>`
///          text mandated by REQ-030.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FetchError {
    /// @brief Non-success HTTP status response (for example HTTP 429 or 503) (REQ-014).
    Status {
        /// @brief HTTP status code of the response.
        status: u16,
    },
    /// @brief Expiry of the 2-second request budget (CTN-006).
    Timeout {
        /// @brief Transport detail naming the expired timeout phase.
        detail: String,
    },
    /// @brief Transport-level failure (DNS, connection, TLS, protocol) (REQ-014).
    Transport {
        /// @brief Transport error text.
        detail: String,
    },
    /// @brief Unparsable payload or missing version member.
    Payload {
        /// @brief Payload error text.
        detail: String,
    },
}

impl fmt::Display for FetchError {
    /// @brief Render the error as the `<reason>` text of REQ-030.
    /// @param f Output formatter.
    /// @return `fmt::Result` of the formatter.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FetchError::Status { status } => {
                let reason = ureq::http::StatusCode::from_u16(*status)
                    .ok()
                    .and_then(|code| code.canonical_reason())
                    .unwrap_or("");
                write!(f, "HTTP {status} {reason}")
            }
            FetchError::Timeout { detail } => write!(f, "timeout ({detail})"),
            FetchError::Transport { detail } => write!(f, "network error: {detail}"),
            FetchError::Payload { detail } => write!(f, "payload error: {detail}"),
        }
    }
}

impl std::error::Error for FetchError {}

/// @brief Injected HTTPS transport boundary of the version check.
/// @details Production code binds `HttpTransport`; tests bind a fake that
///          returns canned bodies or errors, so no real network access is
///          ever required to exercise the check logic (TST-005 to TST-007).
pub trait Transport {
    /// @brief GET the JSON body of one version source.
    /// @param target Version source to query.
    /// @return Response body text.
    /// @exception FetchError On HTTP status, timeout, transport, or
    ///            payload-level failure.
    fn fetch(&mut self, target: FetchTarget) -> Result<String, FetchError>;
}

/// @brief Production HTTPS transport built on the blocking `ureq` client (A-08).
/// @details One agent per request carries the hardcoded global timeout
///          (`timeout_global`: DNS lookup through the end of the response
///          body, CTN-006). Every request carries the `User-Agent` header
///          identifying the application (A-18) and the source-specific
///          `Accept` header. A 4xx or 5xx status maps to `FetchError::Status`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpTransport {
    /// @brief Global request budget applied to every request.
    timeout: Duration,
    /// @brief `User-Agent` header value identifying the application.
    user_agent: String,
}

impl HttpTransport {
    /// @brief Build the production transport for one application identity.
    /// @param user_agent `User-Agent` header value (for example `githubtemplaterust/0.1.0`).
    /// @return Transport with the hardcoded 2-second global timeout.
    /// @satisfies CTN-006 A-18
    pub fn new(user_agent: impl Into<String>) -> Self {
        Self {
            timeout: Duration::from_secs(HTTP_TIMEOUT_SECONDS),
            user_agent: user_agent.into(),
        }
    }

    /// @brief Report the global request budget of the transport.
    /// @return Timeout duration (2 seconds, CTN-006).
    pub fn timeout(&self) -> Duration {
        self.timeout
    }
}

impl Transport for HttpTransport {
    /// @brief GET the JSON body of one version source over HTTPS.
    /// @details Sends one blocking GET with the global timeout, the
    ///          `User-Agent` header, and the `Accept` header of the
    ///          source, then reads the whole response body. Blocks for at
    ///          most the global timeout. Complexity: O(body length).
    /// @param target Version source to query.
    /// @return Response body text.
    /// @exception FetchError::Status On a 4xx or 5xx response;
    ///            FetchError::Timeout On budget expiry;
    ///            FetchError::Transport On connection, DNS, TLS, or
    ///            protocol failure.
    /// @satisfies REQ-009 REQ-014 CTN-006 A-18
    fn fetch(&mut self, target: FetchTarget) -> Result<String, FetchError> {
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(self.timeout))
            .build()
            .into();
        let response = agent
            .get(target.endpoint())
            .header("Accept", target.accept())
            .header("User-Agent", self.user_agent.as_str())
            .call()
            .map_err(|error| classify_error(&error))?;
        let mut body = response.into_body();
        let text = body
            .read_to_string()
            .map_err(|error| classify_error(&error))?;
        Ok(text)
    }
}

/// @brief Map one `ureq` error onto the `FetchError` classification.
/// @details Status errors keep their code; transport-level timeouts
///          (dedicated `Timeout` variant or an I/O timeout) map to
///          `Timeout`; every other error maps to `Transport`. Complexity: O(1).
/// @param error Error returned by the `ureq` client.
/// @return Classification carrying the error detail text.
fn classify_error(error: &ureq::Error) -> FetchError {
    match error {
        ureq::Error::StatusCode(status) => FetchError::Status { status: *status },
        ureq::Error::Timeout(timeout) => FetchError::Timeout {
            detail: timeout.to_string(),
        },
        ureq::Error::Io(inner)
            if matches!(
                inner.kind(),
                io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock
            ) =>
        {
            FetchError::Timeout {
                detail: inner.to_string(),
            }
        }
        other => FetchError::Transport {
            detail: other.to_string(),
        },
    }
}

/// @brief Injected side-effect environment of one version-check execution.
/// @details Bundles the three external dependencies of the check logic:
///          the HTTPS transport, the cache file location, and the current
///          epoch captured once before the check (REQ-010, REQ-011 compute
///          the idle-time from that single value).
/// @tparam 'a Lifetime of the borrowed transport.
pub struct CheckEnv<'a> {
    /// @brief HTTPS transport returning a response body or a `FetchError`.
    pub transport: &'a mut dyn Transport,
    /// @brief Absolute cache file path under `$HOME` (DES-007).
    pub cache_path: PathBuf,
    /// @brief Epoch seconds of the check attempt.
    pub now_epoch: i64,
}

impl CheckEnv<'_> {
    /// @brief Query one version source and extract its version string.
    /// @details Fetches the body through the injected transport, then
    ///          applies the source-specific extraction (`extract_crates_version`
    ///          or `extract_github_version`). Complexity: O(body length).
    /// @param target Version source to query.
    /// @return Latest version string of the source.
    /// @exception FetchError On transport, status, timeout, or payload failure.
    fn fetch_latest(&mut self, target: FetchTarget) -> Result<String, FetchError> {
        let body = self.transport.fetch(target)?;
        match target {
            FetchTarget::CratesIo => extract_crates_version(&body),
            FetchTarget::GitHub => extract_github_version(&body),
        }
    }
}

/// @brief Read the current epoch seconds from the system clock.
/// @details Wall-clock read of `SystemTime::now` relative to the Unix
///          epoch; a clock set before the epoch yields `0`. Complexity: O(1).
/// @return Epoch seconds.
pub fn now_epoch() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs() as i64)
        .unwrap_or(0)
}

/// @brief Resolve the absolute cache file path from a home directory (DES-007).
/// @details Appends `CACHE_RELATIVE_PATH` to `home`; the caller derives
///          `home` from the `$HOME` environment variable (CTN-008). Does
///          not create directories. Complexity: O(1).
/// @param home Home directory base path.
/// @return Cache file path `<home>/.cache/githubtemplaterust/check_version_idle-time.json`.
/// @satisfies DES-007 CTN-008
pub fn cache_path(home: &Path) -> PathBuf {
    CACHE_RELATIVE_PATH
        .iter()
        .fold(home.to_path_buf(), |path, segment| path.join(segment))
}

/// @brief Load the idle-time cache JSON document.
/// @details Returns `None` when the file is absent, unreadable, unparsable,
///          or not a JSON object; callers treat `None` as cache miss
///          (REQ-008). Complexity: O(file length).
/// @param path Cache file path.
/// @return Parsed cache object, or `None` on any miss condition.
/// @satisfies REQ-008
pub fn read_cache(path: &Path) -> Option<Value> {
    let text = fs::read_to_string(path).ok()?;
    let payload: Value = serde_json::from_str(&text).ok()?;
    if !payload.is_object() {
        return None;
    }
    Some(payload)
}

/// @brief Evaluate the idle-time request gate.
/// @details Gate opens on cache miss (`None`), on a non-numeric
///          `idle_time_epoch`, or when `now_epoch` is greater than or
///          equal to `idle_time_epoch`; otherwise it stays closed
///          (REQ-008). Complexity: O(1).
/// @param cache Parsed cache object, or `None` when absent.
/// @param now_epoch Current epoch seconds.
/// @return `true` when an HTTPS request is permitted.
/// @satisfies REQ-008
pub fn gate_allows_request(cache: Option<&Value>, now_epoch: i64) -> bool {
    let Some(cache) = cache else {
        return true;
    };
    match cache
        .get(CACHE_FIELD_IDLE_TIME_EPOCH)
        .and_then(Value::as_f64)
    {
        Some(idle_epoch) => now_epoch as f64 >= idle_epoch,
        None => true,
    }
}

/// @brief Convert a day count since the Unix epoch into a civil date.
/// @details Howard Hinnant's `civil_from_days` algorithm; year range is
///          limited only by `i64`. Complexity: O(1).
/// @param days Days since 1970-01-01 (may be negative).
/// @return Tuple `(year, month in 1..=12, day in 1..=31)`.
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 {
        month_index + 3
    } else {
        month_index - 9
    };
    (
        if month <= 2 { year + 1 } else { year },
        month as u32,
        day as u32,
    )
}

/// @brief Format an epoch value as UTC ISO-8601.
/// @details Renders `YYYY-MM-DDTHH:MM:SSZ` with zero-padded fields;
///          dates before the Unix epoch render with negative years.
///          Complexity: O(1).
/// @param epoch_seconds Epoch seconds to render.
/// @return Timestamp shaped `YYYY-MM-DDTHH:MM:SSZ`.
pub fn human_timestamp(epoch_seconds: i64) -> String {
    let (days, seconds_of_day) = (
        epoch_seconds.div_euclid(86_400),
        epoch_seconds.rem_euclid(86_400),
    );
    let (year, month, day) = civil_from_days(days);
    let (hour, minute, second) = (
        seconds_of_day / 3_600,
        (seconds_of_day % 3_600) / 60,
        seconds_of_day % 60,
    );
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
}

/// @brief Build the four-field idle-time cache document (REQ-010, A-03).
/// @details Field order: `last_check_epoch`, `last_check_human`,
///          `idle_time_epoch`, `idle_time_human`; the idle-time epoch
///          equals the check epoch plus the idle-delay (REQ-011).
///          Complexity: O(1).
/// @param check_epoch Epoch seconds of the check attempt.
/// @param idle_delay_seconds Idle-delay applied after this check.
/// @return Cache JSON object.
/// @satisfies REQ-010 REQ-011
pub fn cache_payload(check_epoch: i64, idle_delay_seconds: i64) -> Value {
    let idle_epoch = check_epoch + idle_delay_seconds;
    let mut payload = Map::new();
    payload.insert(
        CACHE_FIELD_LAST_CHECK_EPOCH.to_owned(),
        Value::from(check_epoch),
    );
    payload.insert(
        CACHE_FIELD_LAST_CHECK_HUMAN.to_owned(),
        Value::String(human_timestamp(check_epoch)),
    );
    payload.insert(
        CACHE_FIELD_IDLE_TIME_EPOCH.to_owned(),
        Value::from(idle_epoch),
    );
    payload.insert(
        CACHE_FIELD_IDLE_TIME_HUMAN.to_owned(),
        Value::String(human_timestamp(idle_epoch)),
    );
    Value::Object(payload)
}

/// @brief Persist the four-field idle-time cache document.
/// @details Creates missing parent directories, then writes the compact
///          JSON document (field order fixed by `cache_payload`, separators
///          of `config::json_document`). The
///          prior cache file survives any failure because the write never
///          truncates before the new content is serialized. Complexity:
///          O(1).
/// @param path Cache file path.
/// @param check_epoch Epoch seconds of the check attempt.
/// @param idle_delay_seconds Idle-delay applied after this check.
/// @return `Ok(())` after the write, or the I/O error.
/// @exception io::Error When directory creation or the file write fails.
/// @post On success the file holds exactly the four cache fields.
/// @satisfies REQ-010 REQ-011 DES-007
pub fn write_cache(path: &Path, check_epoch: i64, idle_delay_seconds: i64) -> io::Result<()> {
    let text = super::config::json_document(&cache_payload(check_epoch, idle_delay_seconds));
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, text)
}

/// @brief Persist the cache on a best-effort basis (REQ-046).
/// @details Swallows every error of `write_cache` silently: a failing
///          cache write never aborts the CLI, never prints, and never
///          alters the dispatch path; the next gate evaluation simply
///          treats the cache as a miss. Complexity: O(1).
/// @param path Cache file path.
/// @param check_epoch Epoch seconds of the check attempt.
/// @param idle_delay_seconds Idle-delay applied after this check.
/// @satisfies REQ-046
pub fn persist_cache(path: &Path, check_epoch: i64, idle_delay_seconds: i64) {
    let _ = write_cache(path, check_epoch, idle_delay_seconds);
}

/// @brief Parse a dotted version string into a comparable component vector.
/// @details Strips one leading `v` or `V` prefix, then maps every
///          dot-separated component to the value of its leading ASCII
///          digits (REQ-047): `0.0.7rc1` yields `[0, 0, 7]`; a component
///          without leading digits evaluates as `0`; saturation guards
///          against overflow. Tolerant parsing never fails, so no
///          published version string is ever reported as a check failure.
///          Lexicographic `Vec` ordering equals tuple comparison.
///          Complexity: O(length of `version`).
/// @param version Version or release tag (for example `v1.2.3rc1`).
/// @return Comparable component vector.
/// @satisfies REQ-047
pub fn parse_version(version: &str) -> Vec<u64> {
    let text = version.strip_prefix(['v', 'V']).unwrap_or(version);
    text.split('.')
        .map(|part| {
            part.chars()
                .take_while(|character| character.is_ascii_digit())
                .fold(0u64, |value, character| {
                    value
                        .saturating_mul(10)
                        .saturating_add(u64::from(character as u8 - b'0'))
                })
        })
        .collect()
}

/// @brief Extract the latest version from a crates.io JSON payload (REQ-028).
/// @details Reads `crate.max_stable_version` (latest non-pre-release, the
///          version `cargo install` resolves) and falls back to
///          `crate.max_version` when the stable member is absent or empty.
///          Complexity: O(payload length).
/// @param body Response body of `CRATES_IO_ENDPOINT`.
/// @return Latest version string.
/// @exception FetchError::Payload When the body is not valid JSON, lacks
///            the `crate` object, or carries no version member.
/// @satisfies REQ-028
pub fn extract_crates_version(body: &str) -> Result<String, FetchError> {
    let payload: Value = serde_json::from_str(body).map_err(|error| FetchError::Payload {
        detail: format!("crates.io response is not valid JSON: {error}"),
    })?;
    let version = ["max_stable_version", "max_version"]
        .iter()
        .find_map(|member| {
            payload
                .get("crate")
                .and_then(|crate_object| crate_object.get(member))
                .and_then(Value::as_str)
                .filter(|value| !value.is_empty())
        })
        .ok_or_else(|| FetchError::Payload {
            detail: "crates.io response misses crate.max_stable_version".to_owned(),
        })?;
    Ok(version.to_owned())
}

/// @brief Extract the latest release version from a GitHub release payload (REQ-029).
/// @details Strips one leading `v` or `V` prefix from `tag_name`; the
///          returned value is the latest release tag of any branch, which
///          MAY differ from the `develop` branch head installed by
///          `--upgrade --develop` (REQ-032). Complexity: O(payload length).
/// @param body Response body of `GITHUB_RELEASES_ENDPOINT`.
/// @return Latest release version in `x.y.z` form.
/// @exception FetchError::Payload When the body is not valid JSON or
///            lacks a non-empty `tag_name` string.
/// @satisfies REQ-029
pub fn extract_github_version(body: &str) -> Result<String, FetchError> {
    let payload: Value = serde_json::from_str(body).map_err(|error| FetchError::Payload {
        detail: format!("GitHub release response is not valid JSON: {error}"),
    })?;
    let tag_name = payload
        .get("tag_name")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| FetchError::Payload {
            detail: "GitHub release response misses tag_name".to_owned(),
        })?;
    Ok(tag_name
        .strip_prefix(['v', 'V'])
        .unwrap_or(tag_name)
        .to_owned())
}

/// @brief Render one report row with the label padded to 18 characters (REQ-027).
/// @param label Row label (for example `Latest @ crates.io`).
/// @param value Version string or `unknown (<reason>)` placeholder.
/// @return Row shaped `<label padded to 18> : <value>`.
/// @satisfies REQ-027 A-19
pub fn format_report_row(label: &str, value: &str) -> String {
    let padding = REPORT_LABEL_WIDTH.saturating_sub(label.chars().count());
    format!("{label}{} : {value}", " ".repeat(padding))
}

/// @brief Render the failed-source placeholder with its reason.
/// @details REQ-030 mandates the `unknown (<reason>)` shape, where
///          `<reason>` names the actually encountered error; an empty
///          reason degrades to the bare `unknown` placeholder.
/// @param reason String rendering of the encountered error.
/// @return `unknown (<reason>)`, or `unknown` when the reason is empty.
/// @satisfies REQ-030
pub fn unknown_value(reason: &str) -> String {
    if reason.is_empty() {
        return REPORT_UNKNOWN.to_owned();
    }
    format!("{REPORT_UNKNOWN} ({reason})")
}

/// @brief Print a message wrapped in an ANSI color prefix and reset.
/// @param out Writer receiving the colored line plus newline.
/// @param color ANSI SGR prefix (bright green or bright red, REQ-026).
/// @param message Plain-text message content.
/// @return `Ok(())` after the write.
/// @exception io::Error When the writer fails.
/// @satisfies DES-008 REQ-026
pub fn print_colored(out: &mut dyn Write, color: &str, message: &str) -> io::Result<()> {
    writeln!(out, "{color}{message}{ANSI_RESET}")
}

/// @brief Emit the failure note and write the 86400-second cache (REQ-014, REQ-015, A-05).
/// @details The note renders with the hardcoded error color (REQ-026);
///          the cache write is best effort (REQ-046). Complexity: O(1).
/// @param environment Side-effect environment of the running check.
/// @param error Encountered error rendered in the note.
/// @param out Writer receiving the colored failure note.
/// @return `Ok(())` after the write.
/// @exception io::Error When the writer fails.
/// @satisfies REQ-014 REQ-015 REQ-026 REQ-046 A-05
fn report_failure(
    environment: &CheckEnv<'_>,
    error: &FetchError,
    out: &mut dyn Write,
) -> io::Result<()> {
    print_colored(
        out,
        colors::notification_colors().error_color,
        &format!("Version check failed: {error}"),
    )?;
    persist_cache(
        &environment.cache_path,
        environment.now_epoch,
        IDLE_DELAY_FAILURE_SECONDS,
    );
    Ok(())
}

/// @brief Execute the gated (or forced) online version check on crates.io (PRJ-004).
/// @details Flow: cache read, gate evaluation (skipped when `force`),
///          crates.io fetch, version compare, notify, cache write.
///          Notification colors come from the hardcoded embedded color
///          JSON document (REQ-026, REQ-040). Success always refreshes the
///          cache with the 3600-second idle-delay (REQ-013, A-04); fetch
///          or parse failures print the hardcoded error note and back off
///          86400 seconds (REQ-014, REQ-015, A-05). The function always
///          returns normally; callers continue parsing (A-06). The caller
///          in `core::dispatch` suppresses this call when the
///          configuration switch `version_check:disable-version-check` is
///          enabled (REQ-043).
/// @param environment Side-effect environment of the check (transport, cache path, clock).
/// @param installed_version Installed version in `x.y.z` format.
/// @param force `true` bypasses the idle-time gate (REQ-007).
/// @param out Writer receiving the optional notification.
/// @return `Ok(())` after completion; the check outcome never surfaces as an error.
/// @exception io::Error When the writer fails.
/// @satisfies REQ-007 REQ-008 REQ-009 REQ-010 REQ-011 REQ-012 REQ-013 REQ-014 REQ-015 REQ-026 REQ-046 REQ-047
pub fn run_version_check(
    environment: &mut CheckEnv<'_>,
    installed_version: &str,
    force: bool,
    out: &mut dyn Write,
) -> io::Result<()> {
    let palette = colors::notification_colors();
    let cache = read_cache(&environment.cache_path);
    if !force && !gate_allows_request(cache.as_ref(), environment.now_epoch) {
        return Ok(());
    }
    let latest_version = match environment.fetch_latest(FetchTarget::CratesIo) {
        Ok(version) => version,
        Err(error) => return report_failure(environment, &error, out),
    };
    if parse_version(&latest_version) > parse_version(installed_version) {
        print_colored(
            out,
            palette.new_version_color,
            &format!(
                "New version available: {latest_version} (installed version: {installed_version})"
            ),
        )?;
    }
    persist_cache(
        &environment.cache_path,
        environment.now_epoch,
        IDLE_DELAY_SUCCESS_SECONDS,
    );
    Ok(())
}

/// @brief Execute the forced dual-source version report (`--ver`, REQ-002).
/// @details Flow: fetch crates.io, fetch GitHub, emit the three aligned
///          rows. Each failed fetch emits one bright red note naming the
///          failed source with the hardcoded error color (REQ-030) and its
///          row prints `unknown (<reason>)`, carrying the actually
///          encountered error, in place of the version (REQ-030). Rows
///          print in order: installed, crates.io, GitHub; version columns
///          aligned through the 18-character label pad (REQ-027). The idle
///          gate and the cache read are bypassed (REQ-002); the cache
///          write follows the crates.io outcome only: 3600 seconds on
///          success, 86400 seconds on failure (REQ-031). The function
///          always returns normally (A-06).
/// @param environment Side-effect environment of the report (transport, cache path, clock).
/// @param installed_version Installed version in `x.y.z` format.
/// @param out Writer receiving the failure notes and the three report rows.
/// @return `Ok(())` after completion; a failed source never surfaces as an error.
/// @exception io::Error When the writer fails.
/// @satisfies REQ-002 REQ-026 REQ-027 REQ-028 REQ-029 REQ-030 REQ-031 REQ-046
pub fn run_version_report(
    environment: &mut CheckEnv<'_>,
    installed_version: &str,
    out: &mut dyn Write,
) -> io::Result<()> {
    let error_color = colors::notification_colors().error_color;
    let crates_io = fetch_report_source(environment, FetchTarget::CratesIo, error_color, out)?;
    let github = fetch_report_source(environment, FetchTarget::GitHub, error_color, out)?;
    writeln!(
        out,
        "{}",
        format_report_row(REPORT_LABEL_INSTALLED, installed_version)
    )?;
    writeln!(
        out,
        "{}",
        format_report_row(REPORT_LABEL_CRATES_IO, &crates_io.value)
    )?;
    writeln!(
        out,
        "{}",
        format_report_row(REPORT_LABEL_GITHUB, &github.value)
    )?;
    let idle_delay = if crates_io.succeeded {
        IDLE_DELAY_SUCCESS_SECONDS
    } else {
        IDLE_DELAY_FAILURE_SECONDS
    };
    persist_cache(&environment.cache_path, environment.now_epoch, idle_delay);
    Ok(())
}

/// @brief Query outcome of one report source row.
/// @details Pairs the structural success flag (drives the REQ-031 cache
///          update) with the rendered row value (version or `unknown (<reason>)`).
struct ReportSource {
    /// @brief `true` when the source returned a version; `false` on any fetch or payload failure.
    succeeded: bool,
    /// @brief Row value: the version string, or `unknown (<reason>)` after a failure.
    value: String,
}

/// @brief Query one report source, emitting its failure note on error.
/// @details On success the row value is the version; on failure the note
///          `Version check failed @ <source>: <error>` prints with the
///          hardcoded error color (REQ-026, REQ-030) and the row value
///          becomes `unknown (<reason>)` (REQ-030). Complexity: O(body length).
/// @param environment Side-effect environment of the report.
/// @param target Version source to query.
/// @param error_color ANSI SGR prefix of the failure note.
/// @param out Writer receiving the optional failure note.
/// @return `ReportSource` holding the success flag and the row value.
/// @exception io::Error When the writer fails.
/// @satisfies REQ-026 REQ-030
fn fetch_report_source(
    environment: &mut CheckEnv<'_>,
    target: FetchTarget,
    error_color: &str,
    out: &mut dyn Write,
) -> io::Result<ReportSource> {
    match environment.fetch_latest(target) {
        Ok(version) => Ok(ReportSource {
            succeeded: true,
            value: version,
        }),
        Err(error) => {
            print_colored(
                out,
                error_color,
                &format!("Version check failed @ {}: {error}", target.source_name()),
            )?;
            Ok(ReportSource {
                succeeded: false,
                value: unknown_value(&error.to_string()),
            })
        }
    }
}
