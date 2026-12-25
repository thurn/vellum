// Generated from the card store by `just card header`: notes go below the end marker.
//! Redcap Heelslasher {3}{R}
//! Creature — Goblin Rogue, 2/3
//!
//! Backup 1 (When this creature enters, put a +1/+1 counter on target creature. If that's another
//! creature, it gains the following ability until end of turn.)
//! First strike
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RedcapHeelslasher
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[backup(&sequence(&backup_effects(
        1,
        &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
    )))])
    .card();
