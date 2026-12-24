// Generated from the card store by `just card header`: notes go below the end marker.
//! Starting Column {3}
//! Artifact
//!
//! Start your engines! (If you have no speed, it starts at 1. It increases once on each of your
//! turns when an opponent loses life. Max speed is 4.)
//! {T}: Add one mana of any color.
//! Max speed — {T}, Sacrifice this artifact: Draw two cards, then discard a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StartingColumn
    .abilities(&[
        Ability::start_your_engines(),
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::max_speed(
            Ability::activated(Cost::of_parts(&[CostPart::TAP, CostPart::SACRIFICE]))
                .effect(&sequence(&[draw(you(), 2), discard(you(), 1)])),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
