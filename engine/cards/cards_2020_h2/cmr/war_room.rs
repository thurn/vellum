// Generated from the card store by `just card header`: notes go below the end marker.
//! War Room
//! Land
//!
//! {T}: Add {C}.
//! {3}, {T}, Pay life equal to the number of colors in your commanders' color identity: Draw a
//! card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarRoom
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(
            mana("{3}"),
            &[
                CostPart::TAP,
                CostPart::LifeFor(&Amount::IdentityColors(Players::You)),
            ],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
