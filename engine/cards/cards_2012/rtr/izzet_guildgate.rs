// Generated from the card store by `just card header`: notes go below the end marker.
//! Izzet Guildgate
//! Land — Gate
//!
//! This land enters tapped.
//! {T}: Add {U} or {R}.
// End of the generated card header.
// Provisional (unread ff0b19c80a7b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IzzetGuildgate
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1010,
            amount: 1,
        }),
    ])
    .card();
