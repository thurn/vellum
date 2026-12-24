// Generated from the card store by `just card header`: notes go below the end marker.
//! Rakdos Drake {2}{B}
//! Creature — Drake, 1/2
//!
//! Flying
//! Unleash (You may have this creature enter with a +1/+1 counter on it. It can't block as long as
//! it has a +1/+1 counter on it.)
// End of the generated card header.
// Provisional (unread 056076181e54, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RakdosDrake
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::UNLEASH[0], Ability::UNLEASH[1]])
    .card();
