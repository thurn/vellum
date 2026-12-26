// Generated from the card store by `just card header`: notes go below the end marker.
//! Foresight {1}{U}
//! Sorcery
//!
//! Search your library for three cards, exile them, then shuffle.
//! Draw a card at the beginning of the next turn's upkeep.
// End of the generated card header.
// Provisional (unread 02e6dd39189c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Foresight
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            Effect::Search {
                player: Players::You,
                filter: Filter::Any,
                count: Amount::Fixed(3),
                found: Found::Exile,
            },
            delay(1),
        ])),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep)).effect(&draw(you(), 1)),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
