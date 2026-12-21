// Generated from the card store by `just card header`: notes go below the end marker.
//! Spire Mangler {2}{B}
//! Creature — Insect, 2/1
//!
//! Flash
//! Flying
//! When this creature enters, target creature you control with flying gets +2/+0 until end of turn.
// End of the generated card header.
// Phase draft 1d4b31e842ab: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpireMangler
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Keywords(Keywords::FLYING),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
