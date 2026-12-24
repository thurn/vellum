// Generated from the card store by `just card header`: notes go below the end marker.
//! Scale of Chiss-Goria {3}
//! Artifact
//!
//! Flash
//! Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
//! {T}: Target creature gets +0/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 0440580c57f1, rulings, ui): `just set debt` says what is left to settle.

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
