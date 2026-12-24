// Generated from the card store by `just card header`: notes go below the end marker.
//! Maraleaf Pixie {G}{U}
//! Creature — Faerie, 2/2
//!
//! Flying
//! {T}: Add {G} or {U}.
// End of the generated card header.
// Provisional (unread fff5c9984b20, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaraleafPixie
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::tap_for_mana(ManaSet {
        colors: 0b01_0010,
        amount: 1,
    })])
    .card();
