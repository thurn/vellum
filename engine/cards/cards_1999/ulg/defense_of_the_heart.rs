// Generated from the card store by `just card header`: notes go below the end marker.
//! Defense of the Heart {3}{G}
//! Enchantment
//!
//! At the beginning of your upkeep, if an opponent controls three or more creatures, sacrifice this
//! enchantment, search your library for up to two creature cards, put those cards onto the
//! battlefield, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "An opponent controls three or more creatures": one opponent alone, so the count is
/// the largest among them.
const OPPONENT_HAS_THREE_CREATURES: Condition = Condition::Compare(
    Amount::Most(
        Players::EachOpponent,
        &Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
    ),
    Comparison::AtLeast,
    Amount::Fixed(3),
);

pub static CARD: CardDef = Printed::DefenseOfTheHeart
    .abilities(
        &[Ability::triggered(&Trigger::step(TurnStep::Upkeep, you()))
            .only_if(&OPPONENT_HAS_THREE_CREATURES)
            .effect(&sequence(&[
                sacrifice(this()),
                Effect::Search {
                    player: you(),
                    filter: Filter::Types(Types::CREATURE),
                    count: Amount::Fixed(2),
                    found: Found::OntoBattlefield,
                },
            ]))],
    )
    .card();
