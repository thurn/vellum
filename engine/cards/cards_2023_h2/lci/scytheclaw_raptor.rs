// Generated from the card store by `just card header`: notes go below the end marker.
//! Scytheclaw Raptor {2}{R}
//! Creature — Dinosaur, 4/3
//!
//! Whenever a player casts a spell, if it's not their turn, this creature deals 4 damage to them.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScytheclawRaptor
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachPlayer, Filter::Any))
            .only_if(&Condition::Not(&Condition::TurnOf(Players::ThatPlayer)))
            .effect(&deal_damage_to(Players::ThatPlayer, 4)),
    ])
    .card();
