// Generated from the card store by `just card header`: notes go below the end marker.
//! War Chariot {3}
//! Artifact
//!
//! {3}, {T}: Target creature gains trample until end of turn.
// End of the generated card header.
// Phase draft 54c56ad1974b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarChariot
    .abilities(
        &[Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::TRAMPLE)],
                Duration::EndOfTurn,
            ))],
    )
    .card();
