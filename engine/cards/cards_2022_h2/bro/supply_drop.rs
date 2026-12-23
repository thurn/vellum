// Generated from the card store by `just card header`: notes go below the end marker.
//! Supply Drop {3}
//! Artifact
//!
//! Flash
//! When this artifact enters, target creature you control gets +2/+2 until end of turn.
//! {4}, {T}, Sacrifice this artifact: Draw a card.
// End of the generated card header.
// Phase draft a82b4fe7981a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SupplyDrop
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&draw(you(), 1)),
    ])
    .card();
