// Generated from the card store by `just card header`: notes go below the end marker.
//! Cosi's Trickster {U}
//! Creature — Merfolk Wizard, 1/1
//!
//! Whenever an opponent shuffles their library, you may put a +1/+1 counter on this creature.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CosisTrickster
    .abilities(&[
        Ability::triggered(&Trigger::shuffles(Players::EachOpponent))
            .effect(&may(you(), &add_counters(this(), CounterKind::PlusOne, 1))),
    ])
    .card();
