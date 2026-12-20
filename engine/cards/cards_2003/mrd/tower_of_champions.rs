// Generated from the card store by `just card header`: notes go below the end marker.
//! Tower of Champions {4}
//! Artifact
//!
//! {8}, {T}: Target creature gets +6/+6 until end of turn.
// End of the generated card header.
// Phase draft ce7d2543987e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TowerOfChampions
    .abilities(
        &[Ability::activated(Cost::of(mana("{8}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(6, 6)],
                Duration::EndOfTurn,
            ))],
    )
    .card();
