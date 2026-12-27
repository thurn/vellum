// Generated from the card store by `just card header`: notes go below the end marker.
//! Shattered Perception {2}{R}
//! Sorcery
//!
//! Discard all the cards in your hand, then draw that many cards.
//! Flashback {5}{R} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShatteredPerception
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Discard {
            player: you(),
            count: Amount::Count(&hand_of(&Players::You)),
        },
        Effect::Draw {
            player: you(),
            count: Amount::ThatMany,
        },
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then])
        .refers(&[(0, Reference::The(ReferenceNoun::Card))])])
    .casting(&[CastingOption::Flashback {
        cost: mana("{5}{R}"),
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
