// Generated from the card store by `just card header`: notes go below the end marker.
//! Demonic Taskmaster {2}{B}
//! Creature — Demon, 4/3
//!
//! Flying
//! At the beginning of your upkeep, sacrifice a creature other than this creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DemonicTaskmaster
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&sacrifice_another(you(), Filter::Types(Types::CREATURE))),
    ])
    .card();
