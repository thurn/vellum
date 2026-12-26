// Generated from the card store by `just card header`: notes go below the end marker.
//! Toluz, Clever Conductor {W/U}{U}{U/B}
//! Legendary Creature — Human Rogue, 3/1
//!
//! When Toluz enters, it connives. (Draw a card, then discard a card. If you discarded a nonland
//! card, put a +1/+1 counter on this creature.)
//! Whenever you discard one or more cards, exile them from your graveyard.
//! When Toluz dies, put the cards exiled with it into their owner's hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ToluzCleverConductor
    .abilities(&[
        when_enters(&connives(this())),
        Ability::triggered(&Trigger::discards(Players::You).batched())
            // A discarded card that went elsewhere, as one with madness does, is not in the
            // graveyard to exile.
            .effect(&exile_linked(matching(
                &Objects::TriggeredOn,
                Filter::InZone(Zone::Graveyard),
            ))),
        Ability::triggered(&Trigger::DIES).effect(&return_to_hand(exiled_with_this())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
