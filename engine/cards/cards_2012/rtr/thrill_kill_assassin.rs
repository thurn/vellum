// Generated from the card store by `just card header`: notes go below the end marker.
//! Thrill-Kill Assassin {1}{B}
//! Creature — Human Assassin, 1/2
//!
//! Deathtouch
//! Unleash (You may have this creature enter with a +1/+1 counter on it. It can't block as long as
//! it has a +1/+1 counter on it.)
// End of the generated card header.
// Phase draft 0bf2a8da25c3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThrillKillAssassin
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::UNLEASH[0], Ability::UNLEASH[1]])
    .card();
