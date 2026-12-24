// Generated from the card store by `just card header`: notes go below the end marker.
//! Taxi Driver {1}{R}
//! Creature — Human Pilot, 3/1
//!
//! {1}, {T}: Target creature gains haste until end of turn.
// End of the generated card header.
// Provisional (unread c3fe09dfd532, rulings, ui): `just set debt` says what is left to settle.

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
