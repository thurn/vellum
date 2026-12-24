// Generated from the card store by `just card header`: notes go below the end marker.
//! Lakeshore Apothecary {1}{U}
//! Creature — Human Cleric, 1/2
//!
//! Vigilance
//! Whenever you draw your second card each turn, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 78a7dd8ba101, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::LakeshoreApothecary
        .keywords(Keywords::VIGILANCE)
        .abilities(&[
            Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
                .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        ])
        .card();
