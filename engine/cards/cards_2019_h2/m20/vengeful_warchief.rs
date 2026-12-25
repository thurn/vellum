// Generated from the card store by `just card header`: notes go below the end marker.
//! Vengeful Warchief {4}{B}
//! Creature — Orc Warrior, 4/4
//!
//! Whenever you lose life for the first time each turn, put a +1/+1 counter on this creature.
//! (Damage causes loss of life.)
// End of the generated card header.
// Provisional (unread bf419ab23f3c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VengefulWarchief
    .abilities(&[
        Ability::triggered(&const { Trigger::loses_life(Players::You) })
            .first_time_each_turn()
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
