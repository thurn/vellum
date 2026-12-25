// Generated from the card store by `just card header`: notes go below the end marker.
//! Sygg, River Cutthroat {U/B}{U/B}
//! Legendary Creature — Merfolk Rogue, 1/3
//!
//! At the beginning of each end step, if an opponent lost 3 or more life this turn, you may draw a
//! card. (Damage causes loss of life.)
// End of the generated card header.
// Provisional (unread f02879cd6a2c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SyggRiverCutthroat
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Most(
                    Players::EachOpponent,
                    &Amount::Tally(Players::You, Tally::LifeLost, Span::ThisTurn),
                ),
                Comparison::AtLeast,
                Amount::Fixed(3),
            ))
            .effect(&may(you(), &draw(you(), 1))),
    ])
    .card();
