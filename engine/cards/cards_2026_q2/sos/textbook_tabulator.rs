// Generated from the card store by `just card header`: notes go below the end marker.
//! Textbook Tabulator {2}{U}
//! Creature — Frog Wizard, 0/3
//!
//! Increment (Whenever you cast a spell, if the amount of mana you spent is greater than this
//! creature's power or toughness, put a +1/+1 counter on this creature.)
//! When this creature enters, surveil 2. (Look at the top two cards of your library, then put any
//! number of them into your graveyard and the rest on top of your library in any order.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TextbookTabulator
    .abilities(&[Ability::increment(), when_enters(&surveil(you(), 2))])
    .card();
