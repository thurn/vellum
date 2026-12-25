// Generated from the card store by `just card header`: notes go below the end marker.
//! Boon-Bringer Valkyrie {3}{W}{W}
//! Creature — Angel Warrior, 4/4
//!
//! Backup 1 (When this creature enters, put a +1/+1 counter on target creature. If that's another
//! creature, it gains the following abilities until end of turn.)
//! Flying, first strike, lifelink
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const KEYWORDS: Keywords = Keywords::FIRST_STRIKE
    .union(Keywords::FLYING)
    .union(Keywords::LIFELINK);

pub static CARD: CardDef = Printed::BoonBringerValkyrie
    .keywords(KEYWORDS)
    .abilities(&[backup(&sequence(&backup_effects(
        1,
        &[Modification::AddKeywords(KEYWORDS)],
    )))])
    .card();
