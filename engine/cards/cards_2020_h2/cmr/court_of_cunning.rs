// Generated from the card store by `just card header`: notes go below the end marker.
//! Court of Cunning {1}{U}{U}
//! Enchantment
//!
//! When this enchantment enters, you become the monarch.
//! At the beginning of your upkeep, any number of target players each mill two cards. If you're the
//! monarch, each of those players mills ten cards instead. (To mill a card, a player puts the top
//! card of their library into their graveyard.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CourtOfCunning
    .abilities(&[
        when_enters(&become_monarch(you())),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::up_to(u8::MAX, TargetKind::Player, Filter::Any))
            .effect(&if_else(
                Condition::Holds(Players::You, PlayerDesignation::Monarch),
                &mill(target_player(), 10),
                &mill(target_player(), 2),
            )),
    ])
    .flavor_words(&[FlavorWord::instead_if(1, "")])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
