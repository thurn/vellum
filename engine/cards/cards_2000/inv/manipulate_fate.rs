// Generated from the card store by `just card header`: notes go below the end marker.
//! Manipulate Fate {1}{U}
//! Sorcery
//!
//! Search your library for three cards, exile them, then shuffle.
//! Draw a card.
// End of the generated card header.
// Provisional (unread d7316f454b8e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ManipulateFate
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Search {
            player: Players::You,
            filter: Filter::Any,
            count: Amount::Fixed(3),
            found: Found::Exile,
        },
        draw(you(), 1),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
