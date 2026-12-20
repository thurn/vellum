// Generated from the card store by `just card header`: notes go below the end marker.
//! Raccoon Rallier {1}{R}
//! Creature — Raccoon Bard, 2/2
//!
//! {T}: Target creature you control gains haste until end of turn. Activate only as a sorcery.
// End of the generated card header.
// Phase draft 41fb2c83b313: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RaccoonRallier
    .abilities(&[Ability::activated(Cost::TAP)
        .as_a_sorcery()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        ))])
    .card();
