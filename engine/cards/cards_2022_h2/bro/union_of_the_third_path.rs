// Generated from the card store by `just card header`: notes go below the end marker.
//! Union of the Third Path {2}{W}
//! Instant
//!
//! Draw a card, then you gain life equal to the number of cards in your hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnionOfTheThirdPath
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 1),
        Effect::GainLife {
            player: you(),
            amount: Amount::Count(&hand_of(&Players::You)),
        },
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
