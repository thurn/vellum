// Generated from the card store by `just card header`: notes go below the end marker.
//! Owlbear {3}{G}{G}
//! Creature — Bird Bear, 4/4
//!
//! Trample
//! Keen Senses — When this creature enters, draw a card.
// End of the generated card header.
// Provisional (unread 91698163f902, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Owlbear
    .keywords(Keywords::TRAMPLE)
    .abilities(&[when_enters(&draw(you(), 1))])
    .flavor_words(&[FlavorWord::new(0, "Keen Senses")])
    .card();
