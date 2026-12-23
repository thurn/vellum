// Generated from the card store by `just card header`: notes go below the end marker.
//! Lion Vulture {3}{B}
//! Creature — Cat Bird, 2/2
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! At the beginning of your end step, if an opponent lost life this turn, put a +1/+1 counter on
//! this creature and draw a card. (Damage causes loss of life.)
// End of the generated card header.
// Phase draft 6dcbce86bd3b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LionVulture
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::EachOpponent, Tally::LifeLost, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&sequence(&[
                add_counters(this(), CounterKind::PlusOne, 1),
                draw(you(), 1),
            ])),
    ])
    .card();
