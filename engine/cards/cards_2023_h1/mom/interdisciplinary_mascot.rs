// Generated from the card store by `just card header`: notes go below the end marker.
//! Interdisciplinary Mascot {6}{U}{U}
//! Creature — Elemental Fractal, 5/5
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! Ward {3}
//! When this creature enters, look at the top four cards of your library. Put one of them into your
//! hand and the rest on the bottom of your library in a random order.
// End of the generated card header.
// Phase draft 440f5bad233c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InterdisciplinaryMascot
    .keywords(Keywords::CONVOKE)
    .abilities(&[
        Ability::ward(Cost::mana(mana("{3}"))),
        when_enters(&dig(you(), 4, taken_into_hand(1), LibraryOrder::Random)),
    ])
    .card();
