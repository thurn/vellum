// Generated from the card store by `just card header`: notes go below the end marker.
//! Raccoon Rallier {1}{R}
//! Creature — Raccoon Bard, 2/2
//!
//! {T}: Target creature you control gains haste until end of turn. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 41fb2c83b313, rulings, ui): `just set debt` says what is left to settle.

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
