// Generated from the card store by `just card header`: notes go below the end marker.
//! Carnival Hellsteed {4}{B}{R}
//! Creature — Nightmare Horse, 5/4
//!
//! First strike, haste
//! Unleash (You may have this creature enter with a +1/+1 counter on it. It can't block as long as
//! it has a +1/+1 counter on it.)
// End of the generated card header.
// Provisional (unread 18ec856b3b7c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CarnivalHellsteed
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::HASTE))
    .abilities(&[Ability::UNLEASH[0], Ability::UNLEASH[1]])
    .card();
