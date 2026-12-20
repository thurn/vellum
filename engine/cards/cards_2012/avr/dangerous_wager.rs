// Generated from the card store by `just card header`: notes go below the end marker.
//! Dangerous Wager {1}{R}
//! Instant
//!
//! Discard your hand, then draw two cards.
// End of the generated card header.
// Phase draft 3ae15cb14563: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
