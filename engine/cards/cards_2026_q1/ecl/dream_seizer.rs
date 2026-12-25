// Generated from the card store by `just card header`: notes go below the end marker.
//! Dream Seizer {3}{B}
//! Creature — Faerie Rogue, 3/2
//!
//! Flying
//! When this creature enters, you may blight 1. If you do, each opponent discards a card. (To
//! blight 1, put a -1/-1 counter on a creature you control.)
// End of the generated card header.
// Provisional (unread b8114a5d1cd6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreamSeizer
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&sequence(&[
        may(
            you(),
            &Effect::Keyword(&KeywordEffect::Blight {
                player: Players::You,
                count: Amount::Fixed(1),
            }),
        ),
        if_then(Condition::Did, &discard(each_opponent(), 1)),
    ]))])
    .card();
