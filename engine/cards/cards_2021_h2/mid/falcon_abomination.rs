// Generated from the card store by `just card header`: notes go below the end marker.
//! Falcon Abomination {2}{U}
//! Creature — Zombie Bird, 2/2
//!
//! Flying
//! When this creature enters, create a 2/2 black Zombie creature token with decayed. (It can't
//! block. When it attacks, sacrifice it at end of combat.)
// End of the generated card header.
// Provisional (unread a61775b1496f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ZOMBIE_DECAYED;

pub static CARD: CardDef = Printed::FalconAbomination
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&create_tokens(you(), &ZOMBIE_DECAYED, 1))])
    .card()
    .creating(&[&ZOMBIE_DECAYED]);
