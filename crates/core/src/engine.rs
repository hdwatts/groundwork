//! Owns the [`Workspace`]. Takes [`Command`]s, publishes snapshots.

use crate::model::{Command, Diff, TicketId};

/// What the interface needs from the engine. Tests and design work use a fake.
pub trait Backend: Send + Sync {
    /// Never blocks.
    fn send(&self, command: Command);
    /// Runs git. Call it away from the interface thread.
    fn diff(&self, ticket: &TicketId) -> anyhow::Result<Diff>;
}
