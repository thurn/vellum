// Generated from the card store by `just card header`: notes go below the end marker.
//! Annoyed Altisaur {5}{G}{G}
//! Creature — Dinosaur, 6/5
//!
//! Reach, trample
//! Cascade (When you cast this spell, exile cards from the top of your library until you exile a
//! nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards
//! on the bottom in a random order.)
// End of the generated card header.
// Provisional (unread 43972a6fda38, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnnoyedAltisaur
    .keywords(Keywords::REACH.union(Keywords::TRAMPLE))
    .abilities(&[Ability::cascade()])
    .card();
