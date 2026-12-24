// Generated from the card store by `just card header`: notes go below the end marker.
//! Makeshift Battalion {2}{W}
//! Creature — Human Soldier, 3/2
//!
//! Battalion — Whenever this creature and at least two other creatures attack, put a +1/+1 counter
//! on this creature.
// End of the generated card header.
// Provisional (unread 095576d8c105, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MakeshiftBattalion
    .abilities(&[Ability::triggered(&Trigger::BATTALION)
        .battalion()
        .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
