// Generated from the card store by `just card header`: notes go below the end marker.
//! Saiba Cryptomancer {1}{U}
//! Creature — Moonfolk Ninja, 0/1
//!
//! Flash
//! Backup 1 (When this creature enters, put a +1/+1 counter on target creature. If that's another
//! creature, it gains the following ability until end of turn.)
//! Hexproof
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SaibaCryptomancer
    .keywords(Keywords::FLASH.union(Keywords::HEXPROOF))
    .abilities(&[backup(&sequence(&backup_effects(
        1,
        &[Modification::AddKeywords(Keywords::HEXPROOF)],
    )))])
    .card();
