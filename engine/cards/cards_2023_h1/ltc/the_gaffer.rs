// Generated from the card store by `just card header`: notes go below the end marker.
//! The Gaffer {2}{W}
//! Legendary Creature — Halfling Peasant, 2/3
//!
//! At the beginning of each end step, if you gained 3 or more life this turn, draw a card.
// End of the generated card header.
// Phase draft 970770305b01: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheGaffer
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(3),
            ))
            .effect(&draw(you(), 1)),
    ])
    .card();
