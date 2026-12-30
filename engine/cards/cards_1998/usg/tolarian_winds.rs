// Generated from the card store by `just card header`: notes go below the end marker.
//! Tolarian Winds {1}{U}
//! Instant
//!
//! Discard all the cards in your hand, then draw that many cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TolarianWinds
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Discard {
            player: you(),
            count: Amount::Count(&hand_of(&Players::You)),
        },
        Effect::Draw {
            player: you(),
            count: Amount::ThatMany,
        },
    ]))])
    .card();
