// Generated from the card store by `just card header`: notes go below the end marker.
//! Gnoll Hunter {1}{G}
//! Creature — Gnoll, 2/2
//!
//! Pack tactics — Whenever this creature attacks, if you attacked with creatures with total power 6
//! or greater this combat, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GnollHunter
    .abilities(&[pack_tactics(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
