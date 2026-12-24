// Generated from the card store by `just card header`: notes go below the end marker.
//! Golgari Guildgate
//! Land — Gate
//!
//! This land enters tapped.
//! {T}: Add {B} or {G}.
// End of the generated card header.
// Provisional (unread 3c5bad69009c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GolgariGuildgate
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0100,
            amount: 1,
        }),
    ])
    .card();
