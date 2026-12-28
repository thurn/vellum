// Generated from the card store by `just card header`: notes go below the end marker.
//! Chisei, Heart of Oceans {2}{U}{U}
//! Legendary Creature — Spirit, 4/4
//!
//! Flying
//! At the beginning of your upkeep, sacrifice Chisei unless you remove a counter from a permanent
//! you control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChiseiHeartOfOceans
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&unless(
            &sacrifice(this()),
            Players::You,
            Cost::of_parts(&[CostPart::remove_any_counter_from(Filter::Any)]),
        )),
    ])
    .card();
