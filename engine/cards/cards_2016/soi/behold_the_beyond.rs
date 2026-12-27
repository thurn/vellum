// Generated from the card store by `just card header`: notes go below the end marker.
//! Behold the Beyond {5}{B}{B}
//! Sorcery
//!
//! Discard your hand. Search your library for three cards, put them into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread 78261ecf17ce, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BeholdTheBeyond
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Discard {
            player: you(),
            count: Amount::Count(&hand_of(&Players::You)),
        },
        Effect::Search {
            player: Players::You,
            filter: Filter::Any,
            count: Amount::Fixed(3),
            found: Found::ItToHand,
        },
    ]))])
    .card();
