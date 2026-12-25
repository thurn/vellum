// Generated from the card store by `just card header`: notes go below the end marker.
//! Thunderwolf Cavalry {4}{W}
//! Creature — Astartes Warrior, 4/4
//!
//! First strike
//! Crushing Teeth — Whenever this creature deals combat damage to a player, put a +1/+1 counter on
//! each other creature you control.
// End of the generated card header.
// Provisional (unread c9569d1bbc32, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThunderwolfCavalry
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&add_counters(
            Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .flavor_words(&[FlavorWord::new(0, "Crushing Teeth")])
    .card();
