// Generated from the card store by `just card header`: notes go below the end marker.
//! Coalition Victory {3}{W}{U}{B}{R}{G}
//! Sorcery
//!
//! You win the game if you control a land of each basic land type and a creature of each color.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EVERY_LAND_TYPE_AND_COLOR: Condition = Condition::All(&[
    Condition::Compare(
        Amount::Distinct(
            Quality::BasicLandType,
            &permanents(Filter::All(&[Filter::Types(Types::LAND), yours()])),
        ),
        Comparison::AtLeast,
        Amount::Fixed(5),
    ),
    Condition::Compare(
        Amount::Distinct(
            Quality::Color,
            &permanents(Filter::All(&[creature(), yours()])),
        ),
        Comparison::AtLeast,
        Amount::Fixed(5),
    ),
]);

pub static CARD: CardDef = Printed::CoalitionVictory
    .abilities(&[Ability::spell().effect(&if_then(
        EVERY_LAND_TYPE_AND_COLOR,
        &Effect::Turn(TurnEffect::WinGame(Players::You)),
    ))])
    .card();
