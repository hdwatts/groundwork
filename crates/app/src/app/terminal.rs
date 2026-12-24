//! A shell in the ticket's own folder.

use super::*;

/// What this tab holds for one ticket, kept while another tab or ticket is open.
#[derive(Default)]
pub struct Terminal;

impl Shell {
    pub(super) fn terminal_tab(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        if let Some(id) = &self.open {
            self.terminals.entry(id.clone()).or_default();
        }
        div().size_full()
    }
}
