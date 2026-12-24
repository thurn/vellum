// Generated from the card store by `just card header`: notes go below the end marker.
//! Twinblade Assassins {3}{B}{G}
//! Creature — Elf Assassin, 5/4
//!
//! At the beginning of your end step, if a creature died this turn, draw a card.
// End of the generated card header.
// Provisional (unread f00c17170620, rulings, ui): `just set debt` says what is left to settle.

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
