// Generated from the card store by `just card header`: notes go below the end marker.
//! Change of Fortune {3}{R}
//! Sorcery
//!
//! Discard your hand, then draw a card for each card you've discarded this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChangeOfFortune
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Discard {
            player: you(),
            count: Amount::Count(&hand_of(&Players::You)),
        },
        Effect::Draw {
            player: you(),
            count: Amount::Tally(Players::You, Tally::CardsDiscarded, Span::ThisTurn),
        },
    ]))])
    .card();
