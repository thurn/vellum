// Generated from the card store by `just card header`: notes go below the end marker.
//! Dangerous Wager {1}{R}
//! Instant
//!
//! Discard your hand, then draw two cards.
// End of the generated card header.
// Provisional (unread 3ae15cb14563, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DangerousWager
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Discard {
            player: you(),
            count: Amount::Count(&hand_of(&Players::You)),
        },
        draw(you(), 2),
    ]))])
    .card();
