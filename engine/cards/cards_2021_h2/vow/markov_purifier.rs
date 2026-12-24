// Generated from the card store by `just card header`: notes go below the end marker.
//! Markov Purifier {1}{W}{B}
//! Creature — Vampire Cleric, 2/3
//!
//! Lifelink
//! At the beginning of your end step, if you gained life this turn, you may pay {2}. If you do,
//! draw a card.
// End of the generated card header.
// Provisional (unread ea19e953d83a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarkovPurifier
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&sequence(&[
                may_pay(you(), mana("{2}")),
                if_then(if_you_do(), &draw(you(), 1)),
            ])),
    ])
    .card();
