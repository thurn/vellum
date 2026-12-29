// Generated from the card store by `just card header`: notes go below the end marker.
//! Naktamun Lorespinner {2}{R}
//! Creature — Jackal Wizard, 3/3
//!
//! At the beginning of your upkeep, if a player has one or fewer cards in hand, this creature
//! becomes prepared. (While it's prepared, you may cast a copy of its spell. Doing so unprepares
//! it.)
//!
//! Wheel of Fortune {2}{R}
//! Sorcery
//!
//! Each player discards their hand, then draws seven cards.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A player has one or fewer cards in hand": whoever has the fewest.
const A_HAND_HAS_ONE_OR_FEWER: Condition = Condition::Compare(
    Amount::Fewest(Players::EachPlayer, &Amount::Count(&hand_of(&Players::You))),
    Comparison::AtMost,
    Amount::Fixed(1),
);

pub static CARD: CardDef = card_with_shape(
    Card::NaktamunLorespinnerWheelOfFortune,
    PrintedShape::NaktamunLorespinner,
    &[
        Printed::NaktamunLorespinner.abilities(&[Ability::triggered(&Trigger::step(
            TurnStep::Upkeep,
            Players::You,
        ))
        .only_if(&A_HAND_HAS_ONE_OR_FEWER)
        .effect(&Effect::SetPrepared {
            objects: this(),
            prepared: true,
        })]),
        Printed::WheelOfFortune
            .abilities(&[Ability::spell().effect(&sequence(&[
                discard_cards(hand_of(&each_player())),
                draw(each_player(), 7),
            ]))])
            .wordings(&[Wording::of(0).joined(&[Join::Then])]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
