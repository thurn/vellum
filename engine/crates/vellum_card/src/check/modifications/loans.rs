//! What the card table refuses of abilities and protection an effect takes from other cards.

use super::super::{Checked, Malformed, Scope};
use crate::effect::Objects;

impl Scope<'_> {
    /// Checks the cards that keywords or protections are borrowed from.
    pub(super) const fn borrowed_from(&self, from: &crate::LentFrom) -> Result<(), Malformed> {
        match from {
            crate::LentFrom::ExiledWithThis(filter) | crate::LentFrom::Graveyards(filter) => {
                self.filter(filter)
            }
            crate::LentFrom::ChosenPermanent | crate::LentFrom::Battlefield(_) => Err(
                Malformed::NotYet("keywords borrowed from permanents on the battlefield"),
            ),
            // The layers keep what they borrow, and no change of a library makes them apply again.
            crate::LentFrom::LibraryTop(_) => Err(Malformed::NotYet(
                "keywords borrowed from the top card of a library",
            )),
            crate::LentFrom::DelvePayment => Err(Malformed::NotYet(
                "protection borrowed from the cards delve exiled",
            )),
            crate::LentFrom::Carried => Err(Malformed::Carried),
            crate::LentFrom::LastChosen => Ok(()),
        }
    }

    /// Checks what a resolving effect lends: the activated abilities of the card whose casting
    /// the ability triggered on, to its own permanent.
    pub(super) const fn resolved_loan(self, objects: &Objects, lent: &crate::Lent) -> Checked {
        match self.ability.trigger() {
            Some(trigger)
                if matches!(
                    (objects, lent.from),
                    (Objects::This, crate::LentFrom::Carried)
                ) && !lent.which.triggered()
                    && matches!(trigger.subject, crate::Subject::Carried(_))
                    && matches!(trigger.event, crate::TriggerEvent::PlaysFrom { .. }) =>
            {
                Ok(())
            }
            _ => Err(Malformed::NotYet(
                "a resolving effect that lends other abilities than the activated ones of a card cast",
            )),
        }
    }
}
