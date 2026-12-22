// Generated from the card store by `just card header`: notes go below the end marker.
//! Huang Zhong, Shu General {2}{W}{W}
//! Legendary Creature — Human Soldier, 2/3
//!
//! Huang Zhong can't be blocked by more than one creature.
// End of the generated card header.
// Phase draft 49e834ec0be6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HuangZhongShuGeneral
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::AtMost(1),
    ))])
    .card();
