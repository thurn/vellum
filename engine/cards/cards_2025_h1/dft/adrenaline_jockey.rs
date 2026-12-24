// Generated from the card store by `just card header`: notes go below the end marker.
//! Adrenaline Jockey {2}{R}
//! Creature — Minotaur Pilot, 3/3
//!
//! Whenever a player casts a spell, if it's not their turn, this creature deals 4 damage to them.
//! Whenever you activate an exhaust ability, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AdrenalineJockey
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachPlayer, Filter::Any))
            .only_if(&Condition::Not(&Condition::TurnOf(Players::ThatPlayer)))
            .effect(&deal_damage_to(Players::ThatPlayer, 4)),
        Ability::triggered(&Trigger::activates_exhaust(Players::You)).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
