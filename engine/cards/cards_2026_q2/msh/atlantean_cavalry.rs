// Generated from the card store by `just card header`: notes go below the end marker.
//! Atlantean Cavalry {2}{U}
//! Creature — Merfolk Soldier, 3/2
//!
//! Vigilance
//! Whenever you draw your second card each turn, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 18d528fc18c8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::AtlanteanCavalry
        .keywords(Keywords::VIGILANCE)
        .abilities(&[
            Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
                .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        ])
        .card();
