// Generated from the card store by `just card header`: notes go below the end marker.
//! Astonishing Spider-Man {2}{U/R}{U/R}
//! Legendary Creature — Spider Human Hero, 4/4
//!
//! Reach
//! Whenever Astonishing Spider-Man attacks, you may discard your hand. If you do, draw a card for
//! each card you've discarded this turn.
// End of the generated card header.
// Provisional (unread 14fb13ba26c1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AstonishingSpiderMan
    .keywords(Keywords::REACH)
    .abilities(&[whenever_attacks(&sequence(&[
        may(
            you(),
            &Effect::Discard {
                player: you(),
                count: Amount::Count(&hand_of(&Players::You)),
            },
        ),
        if_then(
            Condition::Did,
            &Effect::Draw {
                player: you(),
                count: Amount::Tally(Players::You, Tally::CardsDiscarded, Span::ThisTurn),
            },
        ),
    ]))])
    .card();
