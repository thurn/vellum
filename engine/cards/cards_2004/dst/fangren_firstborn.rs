// Generated from the card store by `just card header`: notes go below the end marker.
//! Fangren Firstborn {1}{G}{G}{G}
//! Creature — Beast, 4/2
//!
//! Whenever this creature attacks, put a +1/+1 counter on each attacking creature.
// End of the generated card header.
// Provisional (unread 2adf5a016470, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FangrenFirstborn
    .abilities(&[whenever_attacks(&add_counters(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Attacking,
        ])),
        CounterKind::PlusOne,
        1,
    ))])
    .card();
