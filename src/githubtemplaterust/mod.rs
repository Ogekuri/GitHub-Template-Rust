//! @file mod.rs
//! @brief Root of the `githubtemplaterust` application module tree.
//! @details Declares the six distributed modules held under
//!          `src/githubtemplaterust/` (DES-004, DES-009). `core` owns the
//!          CLI dispatch and the injected side-effect boundary; the other
//!          modules are independent leaves reached only from `core`
//!          (`colors` additionally serves `version_check` and
//!          `config_render`), so management commands, the version check,
//!          and the configuration subsystem stay isolated from one another
//!          (DES-005, DES-006, DES-011).
//!          Module map:
//!          - `core`: gated pre-dispatch, command routing, exit codes.
//!          - `management`: help screen, `--upgrade`, `--uninstall`.
//!          - `version_check`: HTTPS queries, idle-time cache, notifications, `--ver` report.
//!          - `colors`: embedded internal color JSON document.
//!          - `config`: canonical schema, validation, atomic persistence, configuration CLI handlers.
//!          - `config_render`: shared data-driven tree and table renderer of `--print` and `--info`.
//! @satisfies DES-004 DES-005 DES-006 DES-011

pub mod colors;
pub mod config;
pub mod config_render;
pub mod core;
pub mod management;
pub mod version_check;
