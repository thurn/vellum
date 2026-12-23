// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunshower Druid {G}
//! Creature — Frog Druid, 0/2
//!
//! When this creature enters, put a +1/+1 counter on target creature and you gain 1 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunshowerDruid
    .abilities(&[when_enters(&sequence(&[
        add_counters(target(), CounterKind::PlusOne, 1),
        gain_life(you(), 1),
    ]))
    .target(&TargetSpec::creature())])
    .card();
