// Generated from the card store by `just card header`: notes go below the end marker.
//! Iron Lance {2}
//! Artifact
//!
//! {3}, {T}: Target creature gains first strike until end of turn.
// End of the generated card header.
// Phase draft 0c47c0ec3a4f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IronLance
    .abilities(
        &[Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
                Duration::EndOfTurn,
            ))],
    )
    .card();
