// Generated from the card store by `just card header`: notes go below the end marker.
//! Void Attendant {2}{G}
//! Creature — Eldrazi Processor, 2/3
//!
//! Devoid (This card has no color.)
//! {1}{G}, Put a card an opponent owns from exile into that player's graveyard: Create a 1/1
//! colorless Eldrazi Scion creature token. It has "Sacrifice this token: Add {C}."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ELDRAZI_SCION;

pub static CARD: CardDef = Printed::VoidAttendant
    .keywords(Keywords::DEVOID)
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{G}"), &[CostPart::process(1)]))
            .effect(&create_tokens(you(), &ELDRAZI_SCION, 1)),
    ])
    .card()
    .creating(&[&ELDRAZI_SCION]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
