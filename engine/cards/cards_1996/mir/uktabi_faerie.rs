// Generated from the card store by `just card header`: notes go below the end marker.
//! Uktabi Faerie {1}{G}
//! Creature — Faerie, 1/1
//!
//! Flying
//! {3}{G}, Sacrifice this creature: Destroy target artifact.
// End of the generated card header.
// Phase draft 02589890c13d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UktabiFaerie
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}{G}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&destroy(target())),
    ])
    .card();
