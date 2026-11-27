//! @file config.rs
//! @brief Configuration subsystem: canonical schema, strict validation, atomic JSON persistence, path resolution, and configuration CLI handlers.
//! @details Single source of truth driving parsing, validation, defaults,
//!          path discovery, and configuration output (DES-010). State
//!          persists as JSON at `$HOME/.config/githubtemplaterust/config.json`
//!          (CTN-008: the directory derives from `$HOME`; no project-local
//!          configuration layer exists). Version-check transport
//!          parameters (endpoint, timeout, idle-delays) stay hardcoded
//!          constants (CTN-008) and are not part of the schema; the
//!          automatic-check switch is schema state (REQ-042). Handlers
//!          emit valid output on stdout only, report failures on stderr
//!          with exit status 1, and never mutate state on rejected
//!          operations (REQ-023). Every file operation targets an explicit
//!          path so tests isolate the store inside a temporary `$HOME`.
//!          Storage is sparse (REQ-049): the persisted file holds only
//!          parameters whose values differ from their schema defaults;
//!          default-valued members are pruned before validation and every
//!          atomic write, an all-default configuration reduces to an empty
//!          JSON object (REQ-050, REQ-051, DES-101), bootstrap writes that
//!          empty object (REQ-052), and validation accepts files with
//!          absent schema members while rejecting unknown members (REQ-053).
//! @satisfies DES-010 DES-011 DES-014 DES-101 REQ-016 REQ-017 REQ-018 REQ-022 REQ-023 REQ-042 REQ-043 REQ-044 REQ-049 REQ-050 REQ-051 REQ-052 REQ-053 PRJ-006

use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

#[cfg(unix)]
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};

use serde_json::{Map, Value};

use super::management::PROGRAM_NAME;

/// @brief Global configuration directory segments relative to `$HOME`.
/// @details Resolves to `$HOME/.config/githubtemplaterust` (CTN-008).
pub const CONFIG_DIR_SEGMENTS: [&str; 2] = [".config", PROGRAM_NAME];

/// @brief Global configuration JSON file name.
pub const CONFIG_FILE_NAME: &str = "config.json";

/// @brief Canonical token of the version-check schema section.
pub const VERSION_CHECK_SECTION_TOKEN: &str = "version_check";

/// @brief Canonical token of the automatic-check suppression parameter.
pub const DISABLE_VERSION_CHECK_PARAM_TOKEN: &str = "disable-version-check";

/// @brief Ordered allowed values of the suppression parameter (Selection, REQ-042).
pub const DISABLE_VERSION_CHECK_ENUM: &[&str] = &["no", "yes"];

/// @brief Enum token suppressing the automatic online check (REQ-043).
pub const DISABLE_VERSION_CHECK_ENABLED_VALUE: &str = "yes";

/// @brief Schema default keeping the automatic online check enabled (REQ-042).
pub const DISABLE_VERSION_CHECK_DEFAULT_VALUE: &str = "no";

/// @brief Immutable schema descriptor of one configuration parameter.
/// @details `token` equals the CLI path token byte for byte (REQ-022);
///          drives parsing, validation, defaults, display, and
///          documentation (DES-010).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParamSpec {
    /// @brief Canonical CLI path token of the parameter.
    pub token: &'static str,
    /// @brief Schema type label rendered in `--info` headings.
    pub type_label: &'static str,
    /// @brief Concise English description rendered in `--info`.
    pub description: &'static str,
    /// @brief Schema default value restored by `--unset` (REQ-018).
    pub default: &'static str,
    /// @brief Ordered allowed values for Selection parameters.
    pub enum_values: &'static [&'static str],
}

impl ParamSpec {
    /// @brief Render the constraints fragment placed after the type label.
    /// @details Counts the allowed values of the Selection parameter.
    /// @return Constraint summary, for example `2 allowed values`.
    pub fn constraints(&self) -> String {
        format!("{} allowed values", self.enum_values.len())
    }

    /// @brief Render the comma-separated list of allowed values.
    /// @return Allowed values joined by `, `.
    pub fn allowed_values(&self) -> String {
        self.enum_values.join(", ")
    }

    /// @brief Report whether one raw value is an allowed enum token.
    /// @param value Raw value to test (case-sensitive).
    /// @return `true` when `value` equals one allowed token.
    pub fn allows(&self, value: &str) -> bool {
        self.enum_values.contains(&value)
    }
}

/// @brief Immutable schema descriptor of one fixed-schema section.
/// @details Fixed-schema dictionary branch; whole-section `--set`
///          replaces the branch with a schema-compatible JSON object and
///          `--unset` restores all parameter defaults (REQ-018).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SectionSpec {
    /// @brief Canonical CLI path token of the section.
    pub token: &'static str,
    /// @brief Concise English description rendered in `--print` and `--info`.
    pub description: &'static str,
    /// @brief Ordered parameter descriptors of the section.
    pub params: &'static [ParamSpec],
}

impl SectionSpec {
    /// @brief Look up a parameter descriptor by canonical token.
    /// @details Case-sensitive comparison (REQ-022). Complexity: O(number of parameters).
    /// @param token Exact parameter path token.
    /// @return Matching descriptor, or `None` when absent.
    pub fn param(&self, token: &str) -> Option<&'static ParamSpec> {
        self.params
            .iter()
            .find(|candidate| candidate.token == token)
    }
}

/// @brief Schema descriptor of the automatic-check suppression parameter (REQ-042).
pub const DISABLE_VERSION_CHECK_PARAM: ParamSpec = ParamSpec {
    token: DISABLE_VERSION_CHECK_PARAM_TOKEN,
    type_label: "Selection",
    description: "Disable the automatic online version check executed before argument parsing; --ver and --version stay active.",
    default: DISABLE_VERSION_CHECK_DEFAULT_VALUE,
    enum_values: DISABLE_VERSION_CHECK_ENUM,
};

/// @brief Schema descriptor of the version-check section.
pub const VERSION_CHECK_SECTION: SectionSpec = SectionSpec {
    token: VERSION_CHECK_SECTION_TOKEN,
    description: "Online version check executed before argument parsing.",
    params: &[DISABLE_VERSION_CHECK_PARAM],
};

/// @brief Canonical configuration schema (DES-010).
/// @details Declaration order defines canonical display order. The schema
///          defines the `version_check` section holding the
///          `disable-version-check` Selection switch (REQ-042); transport
///          parameters stay hardcoded constants (CTN-008) and notification
///          colors stay hardcoded in the embedded internal color JSON
///          document of `colors.rs` (REQ-040).
pub const SCHEMA: &[SectionSpec] = &[VERSION_CHECK_SECTION];

/// @brief Access the canonical configuration schema.
/// @return Ordered slice of section descriptors.
pub fn schema() -> &'static [SectionSpec] {
    SCHEMA
}

/// @brief Look up one schema section descriptor by canonical token.
/// @details Public schema access point (DES-058): cross-module consumers
///          (renderers, documentation builders) resolve sections through
///          this function instead of module-private indices; `token`
///          equals the CLI path token byte for byte (REQ-022). Complexity:
///          O(number of sections).
/// @param token Exact section path token (case-sensitive).
/// @return Matching descriptor, or `None` when absent.
/// @satisfies DES-010 DES-058
pub fn section(token: &str) -> Option<&'static SectionSpec> {
    SCHEMA.iter().find(|candidate| candidate.token == token)
}

/// @brief Configuration error carrying a user-facing diagnostic.
/// @details Raised for invalid paths, values, JSON, validation failures,
///          and unrecoverable filesystem conditions; handlers render the
///          message on stderr with an `Error:` prefix and exit 1 (REQ-023).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigError {
    /// @brief Diagnostic message printed on stderr.
    pub message: String,
}

impl ConfigError {
    /// @brief Build one configuration error from a diagnostic message.
    /// @param message Diagnostic message (English, single line).
    /// @return Error value carrying `message`.
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl fmt::Display for ConfigError {
    /// @brief Render the diagnostic message.
    /// @param f Output formatter.
    /// @return `fmt::Result` of the formatter.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ConfigError {}

/// @brief Resolve the absolute global configuration file path.
/// @details Joins the home directory (derived from `$HOME` by the caller,
///          CTN-008) with `CONFIG_DIR_SEGMENTS` and `CONFIG_FILE_NAME`.
///          No project-local configuration layer exists. Complexity: O(1).
/// @param home Home directory base path.
/// @return Absolute path of the global configuration JSON file.
/// @satisfies CTN-008 DES-011
pub fn config_path(home: &Path) -> PathBuf {
    CONFIG_DIR_SEGMENTS
        .iter()
        .fold(home.to_path_buf(), |path, segment| path.join(segment))
        .join(CONFIG_FILE_NAME)
}

/// @brief Build the schema-default configuration payload.
/// @details Section token to parameter token to default value, in
///          canonical schema order (insertion order of the ordered map).
///          Complexity: O(number of parameters).
/// @return JSON object holding every schema default.
/// @note The result is the effective default view (display projection,
///       usage samples, default-value pruning); it is never persisted
///       verbatim because storage keeps only non-default values (REQ-049).
pub fn default_config() -> Value {
    Value::Object(
        SCHEMA
            .iter()
            .map(|section| {
                (
                    section.token.to_owned(),
                    Value::Object(
                        section
                            .params
                            .iter()
                            .map(|param| {
                                (
                                    param.token.to_owned(),
                                    Value::String(param.default.to_owned()),
                                )
                            })
                            .collect(),
                    ),
                )
            })
            .collect(),
    )
}

/// @brief Prune schema-default values from a configuration payload.
/// @details Schema-driven normalization (DES-101): every schema parameter
///          stored with a value equal to its schema default is removed,
///          and every section left without members is removed from the
///          root, so the payload holds only non-default overrides
///          (REQ-049, REQ-050, REQ-051). Absent members, non-object
///          branches, and non-schema keys are left untouched for
///          `validate_config` to accept or reject. Complexity:
///          O(number of schema parameters).
/// @param payload Configuration payload to prune (never mutated).
/// @return Pruned copy holding only values differing from the schema defaults.
/// @satisfies REQ-049 REQ-050 REQ-051 DES-101
pub fn prune_default_values(payload: &Value) -> Value {
    let defaults = default_config();
    let mut pruned = payload.clone();
    let Some(root) = pruned.as_object_mut() else {
        return pruned;
    };
    let mut empty_sections: Vec<&'static str> = Vec::new();
    for section in SCHEMA {
        let Some(branch) = root.get_mut(section.token).and_then(Value::as_object_mut) else {
            continue;
        };
        for param in section.params {
            let default = defaults
                .get(section.token)
                .and_then(|defaults_branch| defaults_branch.get(param.token));
            if branch.get(param.token) == default {
                branch.remove(param.token);
            }
        }
        if branch.is_empty() {
            empty_sections.push(section.token);
        }
    }
    for token in empty_sections {
        root.remove(token);
    }
    pruned
}

/// @brief Serialize one JSON value as one compact JSON document.
/// @details Mirrors the default separators of the reference implementation
///          (`, ` between members and `: ` after keys), so `--get` output
///          and the version-check cache keep their established byte layout;
///          strings use the standard JSON escaping, non-ASCII characters are
///          emitted literally. Complexity: O(value size).
/// @param value JSON value to serialize.
/// @return Compact JSON document text.
/// @satisfies REQ-016 REQ-021
pub fn json_document(value: &Value) -> String {
    let mut text = String::new();
    write_json(value, &mut text);
    text
}

/// @brief Recursive worker of `json_document`.
/// @details Appends the serialized form of `value` to `text`. Complexity:
///          O(value size).
/// @param value JSON value to serialize.
/// @param text Output accumulator, mutated in place.
fn write_json(value: &Value, text: &mut String) {
    match value {
        Value::Null => text.push_str("null"),
        Value::Bool(true) => text.push_str("true"),
        Value::Bool(false) => text.push_str("false"),
        Value::Number(number) => text.push_str(&number.to_string()),
        Value::String(inner) => text.push_str(&Value::String(inner.clone()).to_string()),
        Value::Array(items) => {
            text.push('[');
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    text.push_str(", ");
                }
                write_json(item, text);
            }
            text.push(']');
        }
        Value::Object(map) => {
            text.push('{');
            for (index, (key, item)) in map.iter().enumerate() {
                if index > 0 {
                    text.push_str(", ");
                }
                text.push_str(&Value::String(key.clone()).to_string());
                text.push_str(": ");
                write_json(item, text);
            }
            text.push('}');
        }
    }
}

/// @brief Name the JSON type of one value for diagnostics.
/// @param value JSON value to name.
/// @return One of `object`, `array`, `string`, `number`, `boolean`, `null`.
pub fn json_type_name(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

/// @brief Wrap one token in single quotes for diagnostics.
/// @param token Token to quote.
/// @return `'<token>'`.
fn quoted(token: &str) -> String {
    format!("'{token}'")
}

/// @brief Render a sorted token list in bracketed form for diagnostics.
/// @param tokens Tokens to quote and join.
/// @return `['a', 'b']`-shaped list text.
fn bracketed(tokens: &[&str]) -> String {
    let items: Vec<String> = tokens.iter().map(|token| quoted(token)).collect();
    format!("[{}]", items.join(", "))
}

/// @brief Sort and deduplicate a mutable token vector in place.
/// @param tokens Token vector to order (byte order, as Python `sorted` for ASCII).
fn sorted(tokens: &mut Vec<&str>) {
    tokens.sort_unstable();
    tokens.dedup();
}

/// @brief Build an unknown-key diagnostic.
/// @details Absent schema members are valid sparse storage (REQ-053), so
///          only unknown keys produce mismatch diagnostics.
/// @param prefix Message prefix naming the mismatched level.
/// @param label Label of the unknown-key clause.
/// @param unknown Unknown keys.
/// @return Diagnostic naming the unknown keys.
fn unknown_keys_message(prefix: &str, label: &str, unknown: &[&str]) -> String {
    format!("{prefix}; {label}: {}", bracketed(unknown))
}

/// @brief Validate a configuration payload against the schema (sparse form).
/// @details JSON object root; unknown section and parameter keys are
///          rejected; schema sections and parameters absent from the
///          payload are valid and resolve to their schema defaults
///          (REQ-053); present Selection values are restricted to the
///          parameter enum. Fails without any mutation; callers reject the
///          operation on error (REQ-023). Complexity: O(payload size +
///          number of schema parameters).
/// @param payload Parsed JSON configuration payload.
/// @return `Ok(())` when the payload conforms to the sparse schema contract.
/// @exception ConfigError On root-type, unknown-key, branch-type, or
///            enum-membership mismatch; the message names the offending path.
/// @satisfies DES-010 REQ-017 REQ-018 REQ-022 REQ-042 REQ-049 REQ-053
pub fn validate_config(payload: &Value) -> Result<(), ConfigError> {
    let Some(root) = payload.as_object() else {
        return Err(ConfigError::new(format!(
            "configuration root must be a JSON object; got {}",
            json_type_name(payload)
        )));
    };
    let mut unknown_sections: Vec<&str> = root
        .keys()
        .map(String::as_str)
        .filter(|token| section(token).is_none())
        .collect();
    sorted(&mut unknown_sections);
    if !unknown_sections.is_empty() {
        return Err(ConfigError::new(unknown_keys_message(
            "configuration sections mismatch",
            "unknown sections",
            &unknown_sections,
        )));
    }
    for section in SCHEMA {
        let Some(branch_value) = root.get(section.token) else {
            continue;
        };
        let Some(branch) = branch_value.as_object() else {
            return Err(ConfigError::new(format!(
                "section {} must be a JSON object; got {}",
                section.token,
                json_type_name(branch_value)
            )));
        };
        let mut unknown_params: Vec<&str> = branch
            .keys()
            .map(String::as_str)
            .filter(|token| section.param(token).is_none())
            .collect();
        sorted(&mut unknown_params);
        if !unknown_params.is_empty() {
            return Err(ConfigError::new(unknown_keys_message(
                &format!("section {} parameters mismatch", section.token),
                "unknown",
                &unknown_params,
            )));
        }
        for param in section.params {
            let Some(value) = branch.get(param.token) else {
                continue;
            };
            if !value.as_str().is_some_and(|text| param.allows(text)) {
                return Err(ConfigError::new(format!(
                    "invalid value for {}:{}: {}; allowed values: {}",
                    section.token,
                    param.token,
                    value,
                    param.allowed_values()
                )));
            }
        }
    }
    Ok(())
}

/// @brief Open the same-directory temporary file used by the atomic write.
/// @details `create_new` guarantees exclusivity (never truncates an
///          existing file); on Unix the file is created with mode `0600`
///          like `mkstemp`. Complexity: O(1).
/// @param path Temporary file path.
/// @return Opened write-only file handle.
/// @exception io::Error When the file exists or cannot be created.
fn open_temporary(path: &Path) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    options.mode(0o600);
    options.open(path)
}

/// @brief Read the permission bits of an existing target file.
/// @details On Unix returns the `0o777` mask of the current file mode, or
///          `None` when the target does not exist; other platforms always
///          return `None` (no mode preservation).
/// @param path Target file path.
/// @return Permission bits, or `None`.
fn read_prior_mode(path: &Path) -> Option<u32> {
    #[cfg(unix)]
    {
        fs::metadata(path)
            .ok()
            .map(|metadata| metadata.permissions().mode() & 0o777)
    }
    #[cfg(not(unix))]
    {
        let _ = path;
        None
    }
}

/// @brief Apply prior permission bits to the temporary file.
/// @details No-op without prior bits or on non-Unix platforms. Complexity: O(1).
/// @param temporary_path Temporary file path.
/// @param mode Permission bits read by `read_prior_mode`.
/// @return `Ok(())` after applying the mode.
/// @exception io::Error When the mode cannot be applied.
fn apply_prior_mode(temporary_path: &Path, mode: Option<u32>) -> io::Result<()> {
    #[cfg(unix)]
    if let Some(mode) = mode {
        fs::set_permissions(temporary_path, fs::Permissions::from_mode(mode))?;
    }
    #[cfg(not(unix))]
    let _ = (temporary_path, mode);
    Ok(())
}

/// @brief Write, fsync, and atomically move the temporary file onto the target.
/// @details Sequence of the atomic replace (DES-014): write all bytes,
///          flush, fsync, close, apply the prior permission bits, then
///          `fs::rename` onto the target path. Complexity: O(text length).
/// @param temporary Open write-only temporary file handle.
/// @param temporary_path Path of the temporary file (same directory as the target).
/// @param target Target file path replaced by the rename.
/// @param text Serialized document text.
/// @param prior_mode Permission bits read by `read_prior_mode`.
/// @return `Ok(())` after the rename.
/// @exception io::Error When the write, fsync, mode application, or rename fails.
fn commit_temporary(
    mut temporary: File,
    temporary_path: &Path,
    target: &Path,
    text: &str,
    prior_mode: Option<u32>,
) -> io::Result<()> {
    temporary.write_all(text.as_bytes())?;
    temporary.flush()?;
    temporary.sync_all()?;
    drop(temporary);
    apply_prior_mode(temporary_path, prior_mode)?;
    fs::rename(temporary_path, target)
}

/// @brief Monotonic counter keeping temporary file names unique per process.
static TEMPORARY_COUNTER: AtomicU64 = AtomicU64::new(0);

/// @brief Persist a validated payload atomically (DES-014).
/// @details Serializes the payload with two-space indentation and a
///          trailing newline, creates missing parent directories, writes a
///          same-directory temporary file (`create_new`, mode `0600`),
///          flushes and fsyncs it, preserves the prior target file mode,
///          atomically replaces the target with `fs::rename`, and fsyncs
///          the parent directory on a best-effort basis. The prior valid
///          file survives any failure before the replace; on failure the
///          temporary file is removed. Complexity: O(payload size).
/// @param path Target configuration file path.
/// @param payload Schema-validated payload to store.
/// @return `Ok(())` after the atomic replace.
/// @exception ConfigError When serialization, directory creation, the
///            write or replace sequence, or the mode application fails; the
///            original file stays untouched.
/// @post On success the file holds exactly the serialized payload with
///       two-space indentation and a trailing newline.
/// @satisfies DES-014 REQ-017 REQ-018
pub fn atomic_write_json(path: &Path, payload: &Value) -> Result<(), ConfigError> {
    let mut text = serde_json::to_string_pretty(payload)
        .map_err(|error| ConfigError::new(format!("cannot serialize configuration: {error}")))?;
    text.push('\n');
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| {
            ConfigError::new(format!("cannot prepare configuration write: {error}"))
        })?;
    }
    let prior_mode = read_prior_mode(path);
    let file_name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| CONFIG_FILE_NAME.to_owned());
    let temporary_path = path.with_file_name(format!(
        "{file_name}.{}.{}.tmp",
        std::process::id(),
        TEMPORARY_COUNTER.fetch_add(1, Ordering::Relaxed)
    ));
    let temporary = open_temporary(&temporary_path).map_err(|error| {
        ConfigError::new(format!("cannot prepare configuration write: {error}"))
    })?;
    let write_result = commit_temporary(temporary, &temporary_path, path, &text, prior_mode);
    if let Err(error) = write_result {
        let _ = fs::remove_file(&temporary_path);
        return Err(ConfigError::new(format!(
            "cannot persist configuration: {error}"
        )));
    }
    if let Some(parent) = path.parent() {
        if let Ok(directory) = File::open(parent) {
            let _ = directory.sync_all();
        }
    }
    Ok(())
}

/// @brief Create missing directories and bootstrap an absent file.
/// @details Applicable configuration commands call this before executing.
///          The absent file initializes as an empty JSON object (REQ-052):
///          storage holds only non-default values (REQ-049) and an
///          all-default configuration persists as `{}` (REQ-051). Never
///          overwrites an existing file, valid or not; strict loaders
///          surface invalid files as errors. Complexity: O(1).
/// @param path Global configuration file path.
/// @return `Ok(())` when the file exists or was written as `{}`.
/// @exception ConfigError When directories cannot be created or the
///            bootstrap file cannot be written.
/// @satisfies REQ-049 REQ-051 REQ-052
pub fn ensure_bootstrapped(path: &Path) -> Result<(), ConfigError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| {
            ConfigError::new(format!("cannot initialize configuration: {error}"))
        })?;
    }
    if !path.exists() {
        atomic_write_json(path, &Value::Object(Map::new())).map_err(|error| {
            ConfigError::new(format!(
                "cannot initialize configuration: {}",
                error.message
            ))
        })?;
    }
    Ok(())
}

/// @brief Read and parse the persisted configuration JSON document.
/// @details Requires an existing file, reads it as UTF-8 text, and parses
///          the JSON document; every failure raises without returning a
///          partial result (REQ-023). Complexity: O(file length).
/// @param path Global configuration file path.
/// @return Parsed JSON payload.
/// @exception ConfigError When the file is absent, unreadable, or malformed JSON.
fn read_payload(path: &Path) -> Result<Value, ConfigError> {
    if !path.exists() {
        return Err(ConfigError::new(format!(
            "configuration file not found: {}",
            path.display()
        )));
    }
    let text = fs::read_to_string(path)
        .map_err(|error| ConfigError::new(format!("cannot read configuration file: {error}")))?;
    serde_json::from_str(&text)
        .map_err(|error| ConfigError::new(format!("invalid JSON in {}: {error}", path.display())))
}

/// @brief Load and strictly validate the global configuration.
/// @details Reads the file at `path`, parses JSON, and applies the sparse
///          `validate_config`: absent schema members are valid defaults
///          (REQ-053) and unknown members are rejected; every other
///          failure raises instead of partially succeeding (REQ-022,
///          REQ-023). Complexity: O(file length).
/// @param path Global configuration file path.
/// @return Validated sparse configuration payload (stored overrides only,
///         REQ-049).
/// @exception ConfigError When the file is absent, unreadable, malformed
///            JSON, or schema-invalid.
/// @satisfies REQ-049 REQ-053
pub fn load_strict(path: &Path) -> Result<Value, ConfigError> {
    let payload = read_payload(path)?;
    validate_config(&payload)?;
    Ok(payload)
}

/// @brief Load the schema-shaped display view of the configuration.
/// @details Read-only loader of the schema-driven `--print` and `--info`
///          renderers (DES-010, DES-012): requires a JSON-object root,
///          then projects the payload onto the schema. Content persisted by
///          an older schema version never blocks rendering (TST-008):
///          unknown sections and parameters are dropped, and schema
///          branches or parameters missing from the file fall back to
///          their schema defaults, so the result is always safe for the
///          renderers' direct indexing. Unreadable, malformed, and
///          non-object files remain hard failures (REQ-023). Complexity:
///          O(file length + number of schema parameters).
/// @param path Global configuration file path.
/// @return Schema-shaped payload: section token to parameter token to
///         current value (schema default when absent from the file).
/// @exception ConfigError When the file is absent, unreadable, malformed
///            JSON, or its root is not a JSON object.
/// @satisfies DES-010 TST-008 REQ-019 REQ-023
pub fn load_display(path: &Path) -> Result<Value, ConfigError> {
    let payload = read_payload(path)?;
    let Some(root) = payload.as_object() else {
        return Err(ConfigError::new(format!(
            "configuration root must be a JSON object; got {}",
            json_type_name(&payload)
        )));
    };
    let mut display = Map::new();
    for section in SCHEMA {
        let branch = root.get(section.token).and_then(Value::as_object);
        let mut projected = Map::new();
        for param in section.params {
            let value = branch
                .and_then(|object| object.get(param.token))
                .and_then(Value::as_str)
                .unwrap_or(param.default);
            projected.insert(param.token.to_owned(), Value::String(value.to_owned()));
        }
        display.insert(section.token.to_owned(), Value::Object(projected));
    }
    Ok(Value::Object(display))
}

/// @brief Materialize the effective configuration from a sparse payload.
/// @details Starts from the schema defaults (`default_config`) and overlays
///          every schema member present in the sparse payload (REQ-049),
///          so direct schema indexing sees one value per member: the stored
///          override, or the schema default when the file omits it
///          (REQ-016, REQ-053). The caller validates the payload first, so
///          unknown keys cannot occur. Complexity: O(number of schema
///          parameters).
/// @param payload Validated sparse configuration payload.
/// @return Full-schema payload holding the effective values.
/// @satisfies REQ-016 REQ-049 REQ-053
fn effective_config(payload: &Value) -> Value {
    let mut effective = default_config();
    let Some(source) = payload.as_object() else {
        return effective;
    };
    let Some(target) = effective.as_object_mut() else {
        return effective;
    };
    for section in SCHEMA {
        let Some(branch) = source.get(section.token).and_then(Value::as_object) else {
            continue;
        };
        let Some(target_branch) = target
            .get_mut(section.token)
            .and_then(Value::as_object_mut)
        else {
            continue;
        };
        for param in section.params {
            if let Some(value) = branch.get(param.token) {
                target_branch.insert(param.token.to_owned(), value.clone());
            }
        }
    }
    effective
}

/// @brief Report whether the automatic version check is disabled.
/// @details Tolerant runtime reader (REQ-044): loads the schema-shaped
///          display view and compares the `disable-version-check` value
///          against the enabling enum token. An absent, unreadable,
///          malformed, or non-object configuration file yields `false`
///          (schema default: check enabled); unknown persisted keys are
///          dropped by the loader, so stale-schema content never enables
///          the suppression (REQ-042, TST-008). Complexity: O(file length).
/// @param path Global configuration file path.
/// @return `true` only when `version_check:disable-version-check` equals
///         the enabling enum token; `false` otherwise.
/// @satisfies REQ-042 REQ-043 REQ-044
pub fn version_check_disabled(path: &Path) -> bool {
    let Ok(display) = load_display(path) else {
        return false;
    };
    display[VERSION_CHECK_SECTION_TOKEN][DISABLE_VERSION_CHECK_PARAM_TOKEN]
        .as_str()
        .is_some_and(|value| value == DISABLE_VERSION_CHECK_ENABLED_VALUE)
}

/// @brief Resolved canonical configuration path.
/// @details Either a whole section or one parameter of a section; tokens
///          are case-sensitive and colon-separated (REQ-022).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigPath {
    /// @brief Whole-section path `Section`.
    Section(&'static SectionSpec),
    /// @brief Parameter path `Section:Parameter`.
    Parameter {
        /// @brief Owning section descriptor.
        section: &'static SectionSpec,
        /// @brief Target parameter descriptor.
        param: &'static ParamSpec,
    },
}

impl ConfigPath {
    /// @brief Access the owning section descriptor.
    /// @return Section descriptor of the resolved path.
    pub const fn section(&self) -> &'static SectionSpec {
        match self {
            ConfigPath::Section(section) => section,
            ConfigPath::Parameter { section, .. } => section,
        }
    }

    /// @brief Render the canonical path text.
    /// @return `Section` or `Section:Parameter`.
    pub fn canonical_path(&self) -> String {
        match self {
            ConfigPath::Section(section) => section.token.to_owned(),
            ConfigPath::Parameter { section, param } => {
                format!("{}:{}", section.token, param.token)
            }
        }
    }
}

/// @brief Render the comma-separated list of valid section tokens.
/// @return Valid sections, or the empty-schema explanation.
fn valid_sections() -> String {
    let tokens: Vec<&str> = SCHEMA.iter().map(|section| section.token).collect();
    if tokens.is_empty() {
        "none (the schema defines no sections)".to_owned()
    } else {
        tokens.join(", ")
    }
}

/// @brief Resolve a canonical configuration path against the schema.
/// @details Case-sensitive colon-separated tokens (REQ-022). This schema
///          defines exactly two depths: `Section` and `Section:Parameter`;
///          no array or map parameters exist, so deeper segments and
///          reserved operation tokens (`append`, `+`, `insert`) are
///          rejected as unknown or misplaced. Complexity: O(path length).
/// @param path Raw canonical path from the CLI.
/// @return Resolved path holding the matching static descriptors.
/// @exception ConfigError On empty paths, empty tokens, unknown section or
///            parameter tokens, and excessive depth; messages list valid
///            alternatives.
/// @satisfies REQ-022 REQ-023
pub fn resolve_path(path: &str) -> Result<ConfigPath, ConfigError> {
    if path.is_empty() {
        return Err(ConfigError::new("configuration path must not be empty"));
    }
    let segments: Vec<&str> = path.split(':').collect();
    if segments.iter().any(|segment| segment.is_empty()) {
        return Err(ConfigError::new(format!(
            "invalid configuration path {}: empty path token",
            quoted(path)
        )));
    }
    let Some(section) = section(segments[0]) else {
        return Err(ConfigError::new(format!(
            "unknown configuration section {} in path {}; valid sections: {}",
            quoted(segments[0]),
            quoted(path),
            valid_sections()
        )));
    };
    match segments.len() {
        1 => Ok(ConfigPath::Section(section)),
        2 => match section.param(segments[1]) {
            Some(param) => Ok(ConfigPath::Parameter { section, param }),
            None => Err(ConfigError::new(format!(
                "unknown parameter {} in section {}; valid parameters: {}",
                quoted(segments[1]),
                section.token,
                section
                    .params
                    .iter()
                    .map(|param| param.token)
                    .collect::<Vec<&str>>()
                    .join(", ")
            ))),
        },
        _ => Err(ConfigError::new(format!(
            "invalid configuration path {}: the schema defines at most Section:Parameter; array, map, and index tokens are not part of this schema",
            quoted(path)
        ))),
    }
}

/// @brief Extract the JSON value stored at a resolved path.
/// @details Depth 1 yields the section object; depth 2 yields the
///          parameter value; the caller serializes it with `json_document`.
///          Complexity: O(1).
/// @param payload Validated or schema-shaped configuration payload.
/// @param path Resolved path from `resolve_path`.
/// @return Reference to the stored value.
/// @pre `payload` holds the section and parameter keys of `path`.
pub fn get_value<'a>(payload: &'a Value, path: &ConfigPath) -> &'a Value {
    let branch = &payload[path.section().token];
    match path {
        ConfigPath::Section(_) => branch,
        ConfigPath::Parameter { param, .. } => &branch[param.token],
    }
}

/// @brief Parse a raw CLI operand into the schema type of one parameter.
/// @details Selection parameters accept exactly one enum token; JSON
///          quoting is not stripped, so quoted input is rejected (REQ-017
///          typed parsing before write). Complexity: O(operand length).
/// @param spec Target parameter descriptor.
/// @param raw Raw operand string from the CLI.
/// @return Validated enum token.
/// @exception ConfigError When `raw` is not an allowed value; the message
///            enumerates the valid values.
/// @satisfies REQ-017 REQ-022
pub fn parse_value(spec: &ParamSpec, raw: &str) -> Result<String, ConfigError> {
    if !spec.allows(raw) {
        return Err(ConfigError::new(format!(
            "invalid value for {}: {}; allowed values: {}",
            spec.token,
            quoted(raw),
            spec.allowed_values()
        )));
    }
    Ok(raw.to_owned())
}

/// @brief Borrow the mutable root object of a payload.
/// @details Panic-free replacement for `Value` index mutation: a non-object
///          root yields a `ConfigError` instead of a panic.
/// @param payload Payload owning the root object.
/// @return Mutable reference to the root object.
/// @exception ConfigError When the root is not a JSON object.
fn root_mut(payload: &mut Value) -> Result<&mut Map<String, Value>, ConfigError> {
    let type_name = json_type_name(payload);
    payload.as_object_mut().ok_or_else(|| {
        ConfigError::new(format!(
            "configuration root must be a JSON object; got {type_name}"
        ))
    })
}

/// @brief Apply a validated `--set` mutation and return the sparse result.
/// @details Depth 1 replaces the whole section with a parsed
///          schema-compatible JSON object; depth 2 parses the operand into
///          the parameter schema type (REQ-017) and creates the section
///          branch when the sparse file omits it. The mutation is then
///          normalized by `prune_default_values` (DES-101) so
///          default-valued members are not persisted (REQ-049, REQ-050,
///          REQ-051), and the pruned configuration is validated before
///          returning; the input payload is never mutated. Complexity:
///          O(payload size).
/// @param payload Current validated sparse configuration.
/// @param path Raw canonical target path.
/// @param raw Raw value operand from the CLI.
/// @return New validated configuration pruned of default-valued members.
/// @exception ConfigError On path, JSON, type, enum, or whole-config
///            validation failure; no mutation occurs.
/// @satisfies REQ-017 REQ-023 REQ-049 REQ-050 REQ-051 DES-101
pub fn set_value(payload: &Value, path: &str, raw: &str) -> Result<Value, ConfigError> {
    let resolved = resolve_path(path)?;
    let mut updated = payload.clone();
    match resolved {
        ConfigPath::Section(section) => {
            let replacement: Value = serde_json::from_str(raw).map_err(|error| {
                ConfigError::new(format!(
                    "value for section {} is not valid JSON: {error}",
                    section.token
                ))
            })?;
            root_mut(&mut updated)?.insert(section.token.to_owned(), replacement);
        }
        ConfigPath::Parameter { section, param } => {
            let value = parse_value(param, raw)?;
            let branch = root_mut(&mut updated)?
                .entry(section.token.to_owned())
                .or_insert_with(|| Value::Object(Map::new()));
            let Some(object) = branch.as_object_mut() else {
                return Err(ConfigError::new(format!(
                    "section {} must be a JSON object",
                    section.token
                )));
            };
            object.insert(param.token.to_owned(), Value::String(value));
        }
    }
    let pruned = prune_default_values(&updated);
    validate_config(&pruned)?;
    Ok(pruned)
}

/// @brief Apply an `--unset` restore-to-default mutation.
/// @details Depth 1 removes the whole section from the payload; depth 2
///          removes the parameter member from its section (REQ-018):
///          absent members resolve to their schema defaults, so removal is
///          the sparse storage form of the default restore (REQ-049,
///          REQ-051). A missing section or parameter is a no-op. The
///          mutation is normalized by `prune_default_values` (DES-101) and
///          validated before returning; the input payload is never mutated.
///          Complexity: O(payload size).
/// @param payload Current validated sparse configuration.
/// @param path Raw canonical target path.
/// @return New validated configuration pruned of default-valued members.
/// @exception ConfigError On path resolution or validation failure.
/// @satisfies REQ-018 REQ-023 REQ-049 REQ-051 DES-101
pub fn unset_value(payload: &Value, path: &str) -> Result<Value, ConfigError> {
    let resolved = resolve_path(path)?;
    let mut updated = payload.clone();
    {
        let root = root_mut(&mut updated)?;
        match resolved {
            ConfigPath::Section(section) => {
                root.remove(section.token);
            }
            ConfigPath::Parameter { section, param } => {
                if let Some(branch) = root.get_mut(section.token).and_then(Value::as_object_mut) {
                    branch.remove(param.token);
                }
            }
        }
    }
    let pruned = prune_default_values(&updated);
    validate_config(&pruned)?;
    Ok(pruned)
}

/// @brief Extract the operand tokens following one CLI flag.
/// @details Operands are every token after the first flag occurrence; the
///          count must lie within `[minimum, maximum]`, otherwise a usage
///          diagnostic with complete canonical path examples is raised
///          (REQ-022). Complexity: O(argument count).
/// @param args CLI argument tokens excluding the program name.
/// @param flag Exact flag token to locate (for example `--set`).
/// @param minimum Minimum acceptable operand count.
/// @param maximum Maximum acceptable operand count.
/// @return Operand tokens in original order.
/// @exception ConfigError When the flag is absent or the operand count is
///            out of range; the message embeds schema-valid usage examples.
pub fn operand_values(
    args: &[String],
    flag: &str,
    minimum: usize,
    maximum: usize,
) -> Result<Vec<String>, ConfigError> {
    let index = args
        .iter()
        .position(|argument| argument == flag)
        .ok_or_else(|| ConfigError::new(format!("{flag} flag missing from the argument list")))?;
    let values = &args[index + 1..];
    if !(minimum..=maximum).contains(&values.len()) {
        let expected = if minimum == maximum {
            format!("exactly {minimum}")
        } else {
            format!("{minimum} or {maximum}")
        };
        return Err(ConfigError::new(format!(
            "{flag} expects {expected} operand(s); usage examples: {}",
            usage_examples(flag)
        )));
    }
    Ok(values.to_vec())
}

/// @brief Build schema-valid usage examples for one configuration flag.
/// @details Examples derive from the first schema section so they always
///          carry complete canonical paths and real schema-valid values
///          (REQ-022); with an empty schema the generic `<Path>`
///          placeholder documents that every path is rejected.
///          Complexity: O(1).
/// @param flag Exact flag token (for example `--set`).
/// @return ` or `-joined example command operands.
pub fn usage_examples(flag: &str) -> String {
    let Some(section) = SCHEMA.first() else {
        return if matches!(flag, "--print" | "--info" | "--print-raw") {
            quoted(flag)
        } else {
            format!("{} <Path>; the schema defines no sections", quoted(flag))
        };
    };
    if section.params.is_empty() {
        let whole = quoted(&format!("{flag} {}", section.token));
        return if matches!(flag, "--print" | "--info") {
            format!("{} or {whole}", quoted(flag))
        } else {
            whole
        };
    }
    let parameter_path = format!("{}:{}", section.token, section.params[0].token);
    match flag {
        "--get" => format!(
            "{} or {}",
            quoted(&format!("--get {}", section.token)),
            quoted(&format!("--get {parameter_path}"))
        ),
        "--set" => {
            let sample = default_config()[section.token].to_string();
            format!(
                "{} or {}",
                quoted(&format!(
                    "--set {parameter_path} {}",
                    section.params[0].default
                )),
                quoted(&format!("--set {} {sample}", section.token))
            )
        }
        "--unset" => format!(
            "{} or {}",
            quoted(&format!("--unset {parameter_path}")),
            quoted(&format!("--unset {}", section.token))
        ),
        _ => format!(
            "{} or {}",
            quoted(flag),
            quoted(&format!("{flag} {}", section.token))
        ),
    }
}

/// @brief Report a configuration failure and yield the exit status.
/// @details Diagnostics go to the error writer with an `Error:` prefix; the
///          success writer stays untouched so no partial output exists
///          (REQ-023). Complexity: O(message length).
/// @param error Failure carrying the diagnostic message.
/// @param err Writer receiving the diagnostic line.
/// @return `Ok(1)` after the write (exit status 1, REQ-023).
/// @exception io::Error When the writer fails.
pub fn fail(error: &ConfigError, err: &mut dyn Write) -> io::Result<i32> {
    writeln!(err, "Error: {error}")?;
    Ok(1)
}

/// @brief Pop the single operand of a validated one-operand list.
/// @param operands Operand list validated to hold exactly one token.
/// @return The operand.
fn single(operands: Vec<String>) -> String {
    operands.into_iter().next().unwrap_or_default()
}

/// @brief Execute `--get Path` (REQ-016).
/// @details Bootstraps storage, loads and strictly validates the sparse
///          file (REQ-053), materializes the effective configuration
///          (schema defaults overlaid with the stored overrides, REQ-049),
///          resolves the canonical path, and prints the resolved value —
///          the stored override, or the schema default when the file omits
///          it — as one valid JSON document on the success writer without
///          decoration (JSON-quoted strings, objects for sections).
///          Complexity: O(file length).
/// @param args CLI argument tokens excluding the program name.
/// @param config_file Global configuration file path.
/// @param out Writer receiving the JSON document on success.
/// @param err Writer receiving the diagnostic on failure.
/// @return `Ok(0)` on success; `Ok(1)` with a diagnostic on failure.
/// @exception io::Error When a writer fails.
/// @satisfies REQ-016 REQ-022 REQ-023 REQ-049 REQ-053
pub fn handle_get(
    args: &[String],
    config_file: &Path,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> io::Result<i32> {
    let outcome = (|| -> Result<String, ConfigError> {
        let path = single(operand_values(args, "--get", 1, 1)?);
        ensure_bootstrapped(config_file)?;
        let payload = effective_config(&load_strict(config_file)?);
        let value = get_value(&payload, &resolve_path(&path)?);
        Ok(json_document(value))
    })();
    match outcome {
        Ok(document) => {
            writeln!(out, "{document}")?;
            Ok(0)
        }
        Err(error) => fail(&error, err),
    }
}

/// @brief Execute `--set Path Value` (REQ-017, DES-014).
/// @details Parses `Value` into the schema type, normalizes the resulting
///          configuration by pruning default-valued members (DES-101,
///          REQ-049), validates it, and persists atomically; success is
///          silent and any rejection leaves the stored file untouched.
///          Complexity: O(file length).
/// @param args CLI argument tokens excluding the program name.
/// @param config_file Global configuration file path.
/// @param out Writer reserved for success output (none is produced).
/// @param err Writer receiving the diagnostic on failure.
/// @return `Ok(0)` on success; `Ok(1)` with a diagnostic on failure.
/// @exception io::Error When a writer fails.
/// @satisfies REQ-017 REQ-022 REQ-023 REQ-049 REQ-050 REQ-051 DES-014 DES-101
pub fn handle_set(
    args: &[String],
    config_file: &Path,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> io::Result<i32> {
    let _ = out;
    let outcome = (|| -> Result<(), ConfigError> {
        let operands = operand_values(args, "--set", 2, 2)?;
        let (path, raw) = (
            operands.first().cloned().unwrap_or_default(),
            operands.get(1).cloned().unwrap_or_default(),
        );
        ensure_bootstrapped(config_file)?;
        let payload = load_strict(config_file)?;
        let updated = set_value(&payload, &path, &raw)?;
        atomic_write_json(config_file, &updated)
    })();
    match outcome {
        Ok(()) => Ok(0),
        Err(error) => fail(&error, err),
    }
}

/// @brief Execute `--unset Path` (REQ-018, DES-014).
/// @details Restores the targeted parameter or section to its schema
///          default by removing the stored members (sparse storage,
///          REQ-049, REQ-051) and persists atomically; success is silent.
///          Complexity: O(file length).
/// @param args CLI argument tokens excluding the program name.
/// @param config_file Global configuration file path.
/// @param out Writer reserved for success output (none is produced).
/// @param err Writer receiving the diagnostic on failure.
/// @return `Ok(0)` on success; `Ok(1)` with a diagnostic on failure.
/// @exception io::Error When a writer fails.
/// @satisfies REQ-018 REQ-022 REQ-023 REQ-049 REQ-051 DES-014 DES-101
pub fn handle_unset(
    args: &[String],
    config_file: &Path,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> io::Result<i32> {
    let _ = out;
    let outcome = (|| -> Result<(), ConfigError> {
        let path = single(operand_values(args, "--unset", 1, 1)?);
        ensure_bootstrapped(config_file)?;
        let payload = load_strict(config_file)?;
        let updated = unset_value(&payload, &path)?;
        atomic_write_json(config_file, &updated)
    })();
    match outcome {
        Ok(()) => Ok(0),
        Err(error) => fail(&error, err),
    }
}

/// @brief Execute `--print-raw` (REQ-021).
/// @details Emits the exact bytes of the global configuration JSON file
///          without parsing, reformatting, headings, or trailing text; no
///          tree formatting is ever applied (on-disk debugging view).
///          Complexity: O(file length).
/// @param args CLI argument tokens excluding the program name.
/// @param config_file Global configuration file path.
/// @param out Writer receiving the raw file bytes.
/// @param err Writer receiving the diagnostic on failure.
/// @return `Ok(0)` on success; `Ok(1)` with a diagnostic on failure.
/// @exception io::Error When a writer fails.
/// @satisfies REQ-021 REQ-023
pub fn handle_print_raw(
    args: &[String],
    config_file: &Path,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> io::Result<i32> {
    let outcome = (|| -> Result<Vec<u8>, ConfigError> {
        operand_values(args, "--print-raw", 0, 0)?;
        ensure_bootstrapped(config_file)?;
        fs::read(config_file)
            .map_err(|error| ConfigError::new(format!("cannot read configuration file: {error}")))
    })();
    match outcome {
        Ok(bytes) => {
            out.write_all(&bytes)?;
            out.flush()?;
            Ok(0)
        }
        Err(error) => fail(&error, err),
    }
}
