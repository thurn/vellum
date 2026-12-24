// Generated from the card store by `just card header`: notes go below the end marker.
//! Marauding Looter {2}{U}{R}
//! Creature — Human Pirate, 4/3
//!
//! Raid — At the beginning of your end step, if you attacked this turn, you may draw a card. If you
//! do, discard a card.
// End of the generated card header.
// Provisional (unread 4c1745f0b86e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaraudingLooter
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::AttackersDeclared, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&sequence(&[
                may(you(), &draw(you(), 1)),
                if_then(Condition::Did, &discard(you(), 1)),
            ])),
    ])
    .card();
