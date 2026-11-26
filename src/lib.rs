//! @file lib.rs
//! @brief Library crate root of `githubtemplaterust`: module tree and public re-exports.
//! @details Declares the distributed application module tree under
//!          `src/githubtemplaterust/` (DES-004) and the renamed skeleton
//!          copy under `src/templaterust/` (CTN-004, A-12). The skeleton
//!          copy is compiled as a library module through an explicit
//!          `#[path]` attribute because its root file is named `main.rs`;
//!          it declares no Cargo target, so exactly the two binary targets
//!          `githubtemplaterust` and `templaterust` exist (DES-003). The
//!          re-exports expose `VERSION` (single version source derived
//!          from `CARGO_PKG_VERSION`) and the CLI entry `core::run` to both
//!          binaries `src/main.rs` and `src/bin/templaterust.rs`, which
//!          invoke the identical dispatch (REQ-048).
//! @satisfies DES-003 DES-004 REQ-048

pub mod githubtemplaterust;

#[path = "templaterust/main.rs"]
pub mod templaterust;

pub use githubtemplaterust::core::{run, VERSION};
pub use githubtemplaterust::{colors, config, config_render, core, management, version_check};
