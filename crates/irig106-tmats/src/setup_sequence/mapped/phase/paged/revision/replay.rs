//! R3c-only replay entry. No active coordinate, raw slice, assessment or label
//! can supply this receiver. ADR-0041/0043 summaries/receipts are not output;
//! ADR-0044's thread-safe, one-input Host remains unchanged.
use super::Revision;
use crate::replay::{Work, Workspace};
impl Revision<'_, '_> {
    pub(in crate::setup_sequence::mapped::phase::paged) fn replay_to(
        &self,
        sink: &mut dyn std::io::Write,
        workspace: &mut Workspace,
        work: &mut Work,
    ) -> std::io::Result<()> {
        crate::replay::emit(self, sink, workspace, work)
    }
}
#[cfg(test)]
mod tests;
