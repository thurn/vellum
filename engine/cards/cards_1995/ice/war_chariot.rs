// Generated from the card store by `just card header`: notes go below the end marker.
//! War Chariot {3}
//! Artifact
//!
//! {3}, {T}: Target creature gains trample until end of turn.
// End of the generated card header.
// Provisional (unread 54c56ad1974b, rulings, ui): `just set debt` says what is left to settle.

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
