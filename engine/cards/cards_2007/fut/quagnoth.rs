// Generated from the card store by `just card header`: notes go below the end marker.
//! Quagnoth {5}{G}
//! Creature — Beast, 4/5
//!
//! Split second (As long as this spell is on the stack, players can't cast spells or activate
//! abilities that aren't mana abilities.)
//! Shroud (This creature can't be the target of spells or abilities.)
//! When a spell or ability an opponent controls causes you to discard this card, return it to your
//! hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Quagnoth
    .keywords(Keywords::SHROUD)
    .abilities(&[
        Ability::split_second(),
        Ability::triggered(&Trigger::DISCARDED_BY_OPPONENT)
            .in_zones(ZoneSet::GRAVEYARD.union(ZoneSet::EXILE))
            .effect(&return_to_hand(this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
