// Generated from the card store by `just card header`: notes go below the end marker.
//! Oracle of Dust {4}{U}
//! Creature — Eldrazi Processor, 3/5
//!
//! Devoid (This card has no color.)
//! {2}, Put a card an opponent owns from exile into that player's graveyard: Draw a card, then
//! discard a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OracleOfDust
    .keywords(Keywords::DEVOID)
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::process(1)]))
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
