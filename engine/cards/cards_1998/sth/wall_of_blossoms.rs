// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Blossoms {1}{G}
//! Creature — Plant Wall, 0/4
//!
//! Defender
//! When this creature enters, draw a card.
// End of the generated card header.
// Provisional (unread 06e0ae1f93f6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WallOfBlossoms
    .keywords(Keywords::DEFENDER)
    .abilities(&[when_enters(&draw(you(), 1))])
    .card();
