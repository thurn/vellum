// Generated from the card store by `just card header`: notes go below the end marker.
//! Orzhov Guildgate
//! Land — Gate
//!
//! This land enters tapped.
//! {T}: Add {W} or {B}.
// End of the generated card header.
// Provisional (unread 3709a1274bf4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrzhovGuildgate
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0101,
            amount: 1,
        }),
    ])
    .card();
