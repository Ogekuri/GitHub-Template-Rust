//! @file main.rs
//! @brief Module root of the renamed skeleton copy of the template.
//! @details Skeleton-schema artifact (CTN-002, CTN-004, A-12): the file
//!          pair `src/templaterust/main.rs` and `src/templaterust/core.rs`
//!          results from the template initialization rename of
//!          `src/skell/main.rs` and `src/skell/core.rs`. It is compiled as
//!          a library module of the crate (declared in `src/lib.rs`
//!          through a `#[path]` attribute) and declares no Cargo target;
//!          the distributed CLI implementation lives under
//!          `src/githubtemplaterust/`. This module root re-exports the
//!          scaffold dispatcher placeholder of `core`.
//! @satisfies CTN-004 A-12

/// @brief Scaffold dispatcher module of the skeleton copy.
/// @details Holds the placeholder `main` function of the skeleton schema.
pub mod core;

/// @brief Re-export the scaffold dispatcher placeholder of the skeleton copy.
/// @details Mirrors the public surface of the skeleton `__init__` module
///          (`main`); the symbol resolves to `templaterust::core::main`.
pub use core::main;
