// Generated from the card store by `just card header`: notes go below the end marker.
//! Invincible Hymn {6}{W}{W}
//! Sorcery
//!
//! Count the number of cards in your library. Your life total becomes that number.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InvincibleHymn
    .abilities(&[Ability::spell().effect(&set_life(
        you(),
        Amount::Count(&library_of(&Players::You)),
    ))])
    .card();
