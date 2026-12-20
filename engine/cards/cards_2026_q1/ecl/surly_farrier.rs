// Generated from the card store by `just card header`: notes go below the end marker.
//! Surly Farrier {1}{G}
//! Creature — Kithkin Citizen, 2/2
//!
//! {T}: Target creature you control gets +1/+1 and gains vigilance until end of turn. Activate only
//! as a sorcery.
// End of the generated card header.
// Phase draft 6742cae36992: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SurlyFarrier
    .abilities(&[Ability::activated(Cost::TAP)
        .as_a_sorcery()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
