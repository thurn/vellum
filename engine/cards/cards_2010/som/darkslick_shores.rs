// Generated from the card store by `just card header`: notes go below the end marker.
//! Darkslick Shores
//! Land
//!
//! This land enters tapped unless you control two or fewer other lands.
//! {T}: Add {U} or {B}.
// End of the generated card header.
// Provisional (unread c2ecd4678814, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarkslickShores
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_few_lands(2)),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0110,
            amount: 1,
        }),
    ])
    .card();
