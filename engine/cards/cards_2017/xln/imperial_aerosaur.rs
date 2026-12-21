// Generated from the card store by `just card header`: notes go below the end marker.
//! Imperial Aerosaur {3}{W}
//! Creature — Dinosaur, 3/3
//!
//! Flying
//! When this creature enters, another target creature you control gets +1/+1 and gains flying until
//! end of turn.
// End of the generated card header.
// Phase draft 39fb47fc0a10: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImperialAerosaur
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )
            .other(),
        )
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::FLYING),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
