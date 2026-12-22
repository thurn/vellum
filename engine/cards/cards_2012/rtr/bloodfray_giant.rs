// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodfray Giant {2}{R}{R}
//! Creature — Giant, 4/3
//!
//! Trample
//! Unleash (You may have this creature enter with a +1/+1 counter on it. It can't block as long as
//! it has a +1/+1 counter on it.)
// End of the generated card header.
// Phase draft 805fbfab08ca: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodfrayGiant
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::UNLEASH[0], Ability::UNLEASH[1]])
    .card();
