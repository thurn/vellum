// Generated from the card store by `just card header`: notes go below the end marker.
//! Solarion {7}
//! Artifact Creature — Construct, 0/0
//!
//! Sunburst (This creature enters with a +1/+1 counter on it for each color of mana spent to cast
//! it.)
//! {T}: Double the number of +1/+1 counters on this creature.
// End of the generated card header.
// Provisional (unread 9263f216a2cc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Solarion
    .abilities(&[
        Ability::sunburst(),
        Ability::activated(Cost::TAP).effect(&double_counters(this(), CounterKind::PlusOne)),
    ])
    .card();
