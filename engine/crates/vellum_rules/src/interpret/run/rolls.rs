//! Whether a row of a results table has told its roll to happen again
//! ([`vellum_card::Effect::RollAgain`]).
//!
//! Implements: none. The rule belongs to [`crate::actions::dice`].

use super::Run;
use crate::interpret::Outcome;
use crate::layout::Layout;

impl<L: Layout> Run<'_, '_, L> {
    /// "Roll again": the roll whose row this instruction is in happens again once the row is done.
    pub(super) fn roll_again(&mut self) -> Outcome<L> {
        self.registers.roll_again = true;
        Outcome {
            did: true,
            ..Outcome::NOTHING
        }
    }

    /// Has the row being carried out say to roll again, or not, as it did before a roll inside it.
    pub(crate) fn set_roll_again(&mut self, again: bool) {
        self.registers.roll_again = again;
    }

    /// Whether the row just carried out said to roll again. The next row starts with no answer.
    pub(crate) fn take_roll_again(&mut self) -> bool {
        std::mem::take(&mut self.registers.roll_again)
    }
}
