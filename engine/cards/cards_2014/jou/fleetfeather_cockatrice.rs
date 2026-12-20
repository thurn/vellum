// Generated from the card store by `just card header`: notes go below the end marker.
//! Fleetfeather Cockatrice {3}{G}{U}
//! Creature — Cockatrice, 3/3
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! Flying, deathtouch
//! {5}{G}{U}: Monstrosity 3. (If this creature isn't monstrous, put three +1/+1 counters on it and
//! it becomes monstrous.)
// End of the generated card header.
// Phase draft 64be48228fdd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FleetfeatherCockatrice
    .keywords(
        Keywords::DEATHTOUCH
            .union(Keywords::FLASH)
            .union(Keywords::FLYING),
    )
    .abilities(&[Ability::activated(Cost::mana(mana("{5}{G}{U}"))).effect(&monstrosity(3))])
    .card();
