// Generated from the card store by `just card header`: notes go below the end marker.
//! Kavaron Turbodrone {2}{R}
//! Artifact Creature — Robot Scout, 2/3
//!
//! {T}: Target creature you control gets +1/+1 and gains haste until end of turn. Activate only as
//! a sorcery.
// End of the generated card header.
// Phase draft ea568796ebb1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KavaronTurbodrone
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
                Modification::AddKeywords(Keywords::HASTE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
