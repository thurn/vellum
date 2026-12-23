// Generated from the card store by `just card header`: notes go below the end marker.
//! Twinblade Assassins {3}{B}{G}
//! Creature — Elf Assassin, 5/4
//!
//! At the beginning of your end step, if a creature died this turn, draw a card.
// End of the generated card header.
// Phase draft f00c17170620: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TwinbladeAssassins
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&draw(you(), 1)),
    ])
    .card();
