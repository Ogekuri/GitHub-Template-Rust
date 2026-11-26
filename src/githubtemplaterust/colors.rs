//! @file colors.rs
//! @brief Hardcoded notification-color registry embedded as one internal JSON document.
//! @details Single source of truth for every notification color (REQ-040):
//!          the embedded JSON document assigns the new-version and error
//!          color tokens (REQ-041) and maps every color token to its ANSI
//!          SGR prefix. No CLI option, configuration file, or environment
//!          surface can alter these values (CTN-008); the document is
//!          parsed once per process through a lazy singleton and the parse
//!          cannot fail at runtime because the document is a compile-time
//!          constant. The parsed palette keeps the declaration order of the
//!          embedded document (serde_json `preserve_order`).
//! @satisfies REQ-026 REQ-040 REQ-041 DES-008

use std::sync::OnceLock;

use serde_json::{Map, Value};

/// @brief Embedded internal JSON document with the hardcoded color configuration (REQ-040).
/// @details Object shape: `notifications` maps `new_version_color` and
///          `error_color` to palette tokens (REQ-041 assignment:
///          `bright_green` / `bright_red`); `palette` maps every color
///          token to its ANSI SGR prefix `ESC [ <code> m`. Escape
///          sequences use the JSON `\u001b` form so the source stays pure
///          printable ASCII.
pub const COLOR_CONFIG_JSON: &str = "{\n  \"notifications\": {\n    \"new_version_color\": \"bright_green\",\n    \"error_color\": \"bright_red\"\n  },\n  \"palette\": {\n    \"bright_green\": \"\\u001b[92m\",\n    \"bright_red\": \"\\u001b[91m\",\n    \"bright_yellow\": \"\\u001b[93m\",\n    \"bright_blue\": \"\\u001b[94m\",\n    \"bright_magenta\": \"\\u001b[95m\",\n    \"bright_cyan\": \"\\u001b[96m\",\n    \"bright_white\": \"\\u001b[97m\"\n  }\n}";

/// @brief Hardcoded ANSI SGR prefixes of the two notification kinds.
/// @details Both fields are slices of the parsed embedded JSON document;
///          they are resolved through the `notifications` assignment of
///          `COLOR_CONFIG_JSON` (REQ-041).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotificationColors {
    /// @brief ANSI SGR prefix wrapping the new-version availability notification (REQ-012).
    pub new_version_color: &'static str,
    /// @brief ANSI SGR prefix wrapping the error notification (REQ-014).
    pub error_color: &'static str,
}

/// @brief Parse the embedded internal color JSON document once per process.
/// @details Lazy process-wide singleton (`OnceLock`); the document is a
///          compile-time constant, therefore the parse result is infallible.
///          Complexity: O(1) after the first call.
/// @return Reference to the parsed JSON object of `COLOR_CONFIG_JSON`.
/// @note A malformed embedded document is a programming defect; the first
///       call panics with the `expect` message instead of failing silently.
pub fn color_config() -> &'static Value {
    static CONFIG: OnceLock<Value> = OnceLock::new();
    CONFIG.get_or_init(|| {
        serde_json::from_str(COLOR_CONFIG_JSON).expect("embedded color JSON document is valid")
    })
}

/// @brief Expose the ordered palette of color token to ANSI SGR prefix.
/// @details Shared registry view of `palette` inside the embedded JSON
///          document, consumed by the `--info` renderer documentation
///          tables (DES-010); iteration order equals the embedded JSON
///          declaration order.
/// @return Reference to the ordered palette object mapping color token to
///         ANSI SGR prefix string.
pub fn palette() -> &'static Map<String, Value> {
    color_config()["palette"]
        .as_object()
        .expect("embedded color JSON document holds a palette object")
}

/// @brief Resolve the hardcoded ANSI prefixes for notifications.
/// @details Selects `palette` entries through the `notifications`
///          assignment of the embedded JSON document (REQ-041); hardcoded
///          values need no I/O and cannot fail (REQ-026). Complexity: O(1).
/// @return `NotificationColors` holding the `new_version_color` and
///         `error_color` ANSI SGR prefix strings.
/// @satisfies REQ-026 REQ-040 REQ-041
pub fn notification_colors() -> NotificationColors {
    let notifications = &color_config()["notifications"];
    let resolve = |assignment: &str| -> &'static str {
        let token = notifications[assignment]
            .as_str()
            .expect("embedded color JSON document holds the notification assignment");
        palette()[token]
            .as_str()
            .expect("embedded color JSON document maps every assigned token")
    };
    NotificationColors {
        new_version_color: resolve("new_version_color"),
        error_color: resolve("error_color"),
    }
}
