// Generated from the card store by `just card header`: notes go below the end marker.
//! Ruin-Lurker Bat {W}
//! Creature — Bat, 1/1
//!
//! Flying, lifelink
//! At the beginning of your end step, if you descended this turn, scry 1. (You descended if a
//! permanent card was put into your graveyard from anywhere.)
// End of the generated card header.
// Phase draft 4a7c347b925d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RuinLurkerBat
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::Descended, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&scry(you(), 1)),
    ])
    .card();
