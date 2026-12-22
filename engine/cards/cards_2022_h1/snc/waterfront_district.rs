// Generated from the card store by `just card header`: notes go below the end marker.
//! Waterfront District
//! Land
//!
//! This land enters tapped.
//! {T}: Add {U} or {B}.
//! {2}{U}{B}, {T}, Sacrifice this land: Draw a card.
// End of the generated card header.
// Phase draft 6a4ef88c8f42: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WaterfrontDistrict
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0110,
            amount: 1,
        }),
        Ability::activated(Cost::of(
            mana("{2}{U}{B}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
