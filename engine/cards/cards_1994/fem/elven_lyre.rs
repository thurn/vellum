// Generated from the card store by `just card header`: notes go below the end marker.
//! Elven Lyre {2}
//! Artifact
//!
//! {1}, {T}, Sacrifice this artifact: Target creature gets +2/+2 until end of turn.
// End of the generated card header.
// Phase draft 94165bd63201: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElvenLyre
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
