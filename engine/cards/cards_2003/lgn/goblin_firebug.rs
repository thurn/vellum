// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Firebug {1}{R}
//! Creature — Goblin, 2/2
//!
//! When this creature leaves the battlefield, sacrifice a land.
// End of the generated card header.
// Provisional (unread baa15b299fa2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinFirebug
    .abilities(&[
        Ability::triggered(&Trigger::LEAVES).effect(&sacrifice_chosen(
            you(),
            Filter::Types(Types::LAND),
            1,
        )),
    ])
    .card();
