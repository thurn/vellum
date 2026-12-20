// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodthorn Taunter {1}{R}
//! Creature — Human Scout, 1/1
//!
//! Haste
//! {T}: Target creature with power 5 or greater gains haste until end of turn.
// End of the generated card header.
// Phase draft 5df42e4dea34: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodthornTaunter
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), power_at_least(5)]),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        ))])
    .card();
