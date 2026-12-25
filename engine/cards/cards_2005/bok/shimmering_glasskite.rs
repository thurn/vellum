// Generated from the card store by `just card header`: notes go below the end marker.
//! Shimmering Glasskite {3}{U}
//! Creature — Spirit, 2/3
//!
//! Flying
//! Whenever this creature becomes the target of a spell or ability for the first time each turn,
//! counter that spell or ability.
// End of the generated card header.
// Provisional (unread 74a26c6b74e8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShimmeringGlasskite
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TARGET_OF_SPELL_OR_ABILITY)
            .first_time_each_turn()
            .effect(&counter(that_card())),
    ])
    .card();
