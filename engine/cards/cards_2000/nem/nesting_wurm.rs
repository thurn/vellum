// Generated from the card store by `just card header`: notes go below the end marker.
//! Nesting Wurm {4}{G}{G}
//! Creature — Wurm, 4/3
//!
//! Trample
//! When this creature enters, you may search your library for up to three cards named Nesting Wurm,
//! reveal them, put them into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread d3f2126b7569, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NestingWurm
    .keywords(Keywords::TRAMPLE)
    .abilities(&[when_enters(&may(
        you(),
        &Effect::Search {
            player: Players::You,
            filter: Filter::Named("Nesting Wurm"),
            count: Amount::Fixed(3),
            found: Found::RevealToHand,
        },
    ))])
    .card();
