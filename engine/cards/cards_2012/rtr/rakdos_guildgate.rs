// Generated from the card store by `just card header`: notes go below the end marker.
//! Rakdos Guildgate
//! Land — Gate
//!
//! This land enters tapped.
//! {T}: Add {B} or {R}.
// End of the generated card header.
// Provisional (unread 51c7d5806a2e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RakdosGuildgate
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1100,
            amount: 1,
        }),
    ])
    .card();
