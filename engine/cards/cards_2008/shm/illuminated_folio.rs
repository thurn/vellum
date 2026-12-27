// Generated from the card store by `just card header`: notes go below the end marker.
//! Illuminated Folio {5}
//! Artifact — Book
//!
//! {1}, {T}, Reveal two cards from your hand that share a color: Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IlluminatedFolio
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[
            CostPart::TAP,
            CostPart::reveal_sharing_color(Filter::Any, 2),
        ],
    ))
    .effect(&draw(you(), 1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
