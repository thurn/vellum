// Generated from the card store by `just card header`: notes go below the end marker.
//! Scale of Chiss-Goria {3}
//! Artifact
//!
//! Flash
//! Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
//! {T}: Target creature gets +0/+1 until end of turn.
// End of the generated card header.
// Phase draft 0440580c57f1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScaleOfChissGoria
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::affinity(&AFFINITY_FOR_ARTIFACTS),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(0, 1)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
