// Generated from the card store by `just card header`: notes go below the end marker.
//! Thunder Drake {3}{U}
//! Creature — Elemental Drake, 2/3
//!
//! Flying
//! Whenever you cast your second spell each turn, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 6ea001aea5fd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThunderDrake
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(
        &Trigger::casts(Players::You, Filter::Any).numbered(CastNumber::ByCaster(2)),
    )
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
