// Generated from the card store by `just card header`: notes go below the end marker.
//! Arrogant Outlaw {2}{B}
//! Creature — Vampire Noble, 3/2
//!
//! When this creature enters, if an opponent lost life this turn, each opponent loses 2 life and
//! you gain 2 life.
// End of the generated card header.
// Phase draft 7832fb83b5d3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArrogantOutlaw
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Tally(Players::EachOpponent, Tally::LifeLost, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .effect(&sequence(&[
            lose_life(each_opponent(), 2),
            gain_life(you(), 2),
        ]))])
    .card();
