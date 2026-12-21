// Generated from the card store by `just card header`: notes go below the end marker.
//! Voracious Vampire {2}{B}
//! Creature — Vampire Knight, 2/2
//!
//! Menace
//! When this creature enters, target Vampire you control gets +1/+1 and gains menace until end of
//! turn.
// End of the generated card header.
// Phase draft b6ad20634269: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoraciousVampire
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Subtype(Subtype::Vampire),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::MENACE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
