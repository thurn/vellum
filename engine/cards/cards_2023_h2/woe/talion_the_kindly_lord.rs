// Generated from the card store by `just card header`: notes go below the end marker.
//! Talion, the Kindly Lord {2}{U}{B}
//! Legendary Creature — Faerie Noble, 3/4
//!
//! Flying
//! As Talion enters, choose a number between 1 and 10.
//! Whenever an opponent casts a spell with mana value, power, or toughness equal to the chosen
//! number, that player loses 2 life and you draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TalionTheKindlyLord
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::replacing(&Replacement::this_enters(Rewrite::Choose(
            ChosenKind::Number { min: 1, max: 10 },
            None,
        ))),
        Ability::triggered(&Trigger::casts(
            Players::EachOpponent,
            Filter::ChosenNumberIs(&[Stat::ManaValue, Stat::Power, Stat::Toughness]),
        ))
        .effect(&sequence(&[lose_life(that_player(), 2), draw(you(), 1)])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
