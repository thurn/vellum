//! What is done as each instruction of a resolution ends, before the next begins.
//!
//! Implements: none. State triggers are matched in `crate::stack::trigger` (see CR 603.8).

use super::Run;
use crate::continuous::layers;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement::event::{EventKind, then_sacrifice};
use crate::stack::trigger;
use crate::table::Capability;

impl<L: Layout> Run<'_, '_, L> {
    /// Ends an instruction in a game with [`Capability::AfterInstruction`].
    ///
    /// A state trigger triggers here if its condition holds between two instructions, as "When you
    /// control no other artifacts" does between the exile and the return of the only other one. It
    /// waits to be put on the stack until the resolution is over. The instructions of a mana ability
    /// or of a replacement effect are left alone: a permanent may be on the battlefield there with
    /// what it enters with still undecided, which is no state that the game is in.
    pub(super) fn after_instruction(&mut self) -> Result<(), Full> {
        let table = self.game.table;
        if table.can(Capability::ReadsSourceStats) {
            self.forget_source_that_stayed();
        }
        if table.can(Capability::OwesSacrifices) {
            then_sacrifice::settle(self.game.state, table, self.game.sink)?;
        }
        if self.resolving.from_stack && table.listens_anywhere().hears(EventKind::State) {
            // The condition is read of what this instruction left (see CR 611.3a).
            layers::refresh(self.game.state, table, self.game.sink)?;
            trigger::match_states(self.game.state, table, Some(&self.resolving.entry))?;
        }
        Ok(())
    }
}
