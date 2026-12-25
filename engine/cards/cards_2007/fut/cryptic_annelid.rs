// Generated from the card store by `just card header`: notes go below the end marker.
//! Cryptic Annelid {3}{U}
//! Creature — Worm Beast, 1/4
//!
//! When this creature enters, scry 1, then scry 2, then scry 3. (To scry X, look at the top X cards
//! of your library, then put any number of them on the bottom and the rest on top in any order.)
// End of the generated card header.
// Provisional (unread 1de26d624f58, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrypticAnnelid
    .abilities(&[
        when_enters(&sequence(&[scry(you(), 1), scry(you(), 2), scry(you(), 3)]))
            .joined(&[vellum_card::Join::Then, vellum_card::Join::Then]),
    ])
    .card();
