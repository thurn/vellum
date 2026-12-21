// Generated from the card store by `just card header`: notes go below the end marker.
//! Eel-Hounds {3}{G}
//! Creature — Fish Dog, 4/2
//!
//! Trample (This creature can deal excess combat damage to the player it's attacking.)
//! Whenever this creature attacks, another target creature you control gets +2/+2 and gains trample
//! until end of turn.
// End of the generated card header.
// Phase draft 1a4ac364858b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EelHounds
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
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
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
