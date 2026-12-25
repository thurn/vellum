// Generated from the card store by `just card header`: notes go below the end marker.
//! Jetting Glasskite {4}{U}{U}
//! Creature — Spirit, 4/4
//!
//! Flying
//! Whenever this creature becomes the target of a spell or ability for the first time each turn,
//! counter that spell or ability.
// End of the generated card header.
// Provisional (unread a7d42e368827, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JettingGlasskite
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TARGET_OF_SPELL_OR_ABILITY)
            .first_time_each_turn()
            .effect(&counter(that_card())),
    ])
    .card();
