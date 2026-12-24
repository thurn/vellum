// Generated from the card store by `just card header`: notes go below the end marker.
//! Thrill-Kill Assassin {1}{B}
//! Creature — Human Assassin, 1/2
//!
//! Deathtouch
//! Unleash (You may have this creature enter with a +1/+1 counter on it. It can't block as long as
//! it has a +1/+1 counter on it.)
// End of the generated card header.
// Provisional (unread 0bf2a8da25c3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThrillKillAssassin
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::UNLEASH[0], Ability::UNLEASH[1]])
    .card();
