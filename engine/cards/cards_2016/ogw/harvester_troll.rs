// Generated from the card store by `just card header`: notes go below the end marker.
//! Harvester Troll {3}{G}
//! Creature — Troll, 2/3
//!
//! When this creature enters, you may sacrifice a creature or land. If you do, put two +1/+1
//! counters on this creature.
// End of the generated card header.
// Provisional (unread c91256d26cf3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HarvesterTroll
    .abilities(&[when_enters(&sequence(&[
        may(
            you(),
            &sacrifice_chosen(
                you(),
                Filter::AnyOf(&[Filter::Types(Types::CREATURE), Filter::Types(Types::LAND)]),
                1,
            ),
        ),
        if_then(
            Condition::Did,
            &add_counters(this(), CounterKind::PlusOne, 2),
        ),
    ]))])
    .card();
