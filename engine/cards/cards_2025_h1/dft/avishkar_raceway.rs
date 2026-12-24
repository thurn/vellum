// Generated from the card store by `just card header`: notes go below the end marker.
//! Avishkar Raceway
//! Land
//!
//! Start your engines! (If you have no speed, it starts at 1. It increases once on each of your
//! turns when an opponent loses life. Max speed is 4.)
//! {T}: Add {C}.
//! Max speed — {3}, {T}, Discard a card: Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvishkarRaceway
    .abilities(&[
        Ability::start_your_engines(),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::max_speed(
            Ability::activated(Cost::of(
                mana("{3}"),
                &[CostPart::TAP, CostPart::discard(Filter::Any)],
            ))
            .effect(&draw(you(), 1)),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
