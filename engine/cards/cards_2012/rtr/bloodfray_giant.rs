// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodfray Giant {2}{R}{R}
//! Creature — Giant, 4/3
//!
//! Trample
//! Unleash (You may have this creature enter with a +1/+1 counter on it. It can't block as long as
//! it has a +1/+1 counter on it.)
// End of the generated card header.
// Provisional (unread 805fbfab08ca, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodfrayGiant
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::UNLEASH[0], Ability::UNLEASH[1]])
    .card();
