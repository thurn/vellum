// Generated from the card store by `just card header`: notes go below the end marker.
//! Taxi Driver {1}{R}
//! Creature — Human Pilot, 3/1
//!
//! {1}, {T}: Target creature gains haste until end of turn.
// End of the generated card header.
// Phase draft c3fe09dfd532: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TaxiDriver
    .abilities(
        &[Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ))],
    )
    .card();
