// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodlust Inciter {R}
//! Creature — Human Warrior, 1/1
//!
//! {T}: Target creature gains haste until end of turn. (It can attack and {T} this turn.)
// End of the generated card header.
// Phase draft 1386f631ac45: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodlustInciter
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        ))])
    .card();
