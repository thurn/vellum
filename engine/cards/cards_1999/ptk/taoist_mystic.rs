// Generated from the card store by `just card header`: notes go below the end marker.
//! Taoist Mystic {2}{G}
//! Creature — Human Mystic, 2/2
//!
//! This creature can't be blocked by creatures with horsemanship.
// End of the generated card header.
// Phase draft 49f372d55e23: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TaoistMystic
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::Matching(&Filter::Keywords(Keywords::HORSEMANSHIP)),
    ))])
    .card();
