// Generated from the card store by `just card header`: notes go below the end marker.
//! Lady of Laughter {3}{W}{W}
//! Creature — Faerie Noble, 4/5
//!
//! Flying
//! Celebration — At the beginning of your end step, if two or more nonland permanents entered the
//! battlefield under your control this turn, draw a card.
// End of the generated card header.
// Provisional (unread 7eb5c6a06b27, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LadyOfLaughter
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(
                    Players::You,
                    Tally::EnteredMatching(&Filter::Not(&Filter::Types(Types::LAND))),
                    Span::ThisTurn,
                ),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ))
            .effect(&draw(you(), 1)),
    ])
    .flavor_words(&[FlavorWord::new(0, "Celebration")])
    .card();
