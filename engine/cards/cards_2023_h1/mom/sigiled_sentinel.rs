// Generated from the card store by `just card header`: notes go below the end marker.
//! Sigiled Sentinel {2}{W}
//! Creature — Human Knight, 2/2
//!
//! Backup 1 (When this creature enters, put a +1/+1 counter on target creature. If that's another
//! creature, it gains the following ability until end of turn.)
//! Vigilance
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SigiledSentinel
    .keywords(Keywords::VIGILANCE)
    .abilities(&[backup(&sequence(&backup_effects(
        1,
        &[Modification::AddKeywords(Keywords::VIGILANCE)],
    )))])
    .card();
