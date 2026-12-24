// Generated from the card store by `just card header`: notes go below the end marker.
//! Dunland Crebain {2}{B}
//! Creature — Bird Horror, 1/1
//!
//! Flying
//! When this creature enters, amass Orcs 2. (Put two +1/+1 counters on an Army you control. It's
//! also an Orc. If you don't control an Army, create a 0/0 black Orc Army creature token first.)
// End of the generated card header.
// Provisional (unread 4839dfd63806, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DunlandCrebain
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&amass(crate::tokens::ORCS, 2))])
    .card()
    .creating(&[&crate::tokens::ORC_ARMY]);
