//! Everything Groundwork does, without an interface.
//!
//! The app sends [`model::Command`]s to an engine and draws the [`model::Workspace`]
//! it gets back. Nothing here knows about windows, so another interface could use it.
//! See `docs/BUILD.md` for who owns which module.

pub mod bridge;
pub mod checks;
pub mod engine;
pub mod git;
pub mod lsp;
pub mod model;
pub mod proposal;
pub mod session;
pub mod setup;
pub mod store;
