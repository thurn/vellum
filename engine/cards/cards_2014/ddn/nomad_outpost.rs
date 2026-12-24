// Generated from the card store by `just card header`: notes go below the end marker.
//! Nomad Outpost
//! Land
//!
//! This land enters tapped.
//! {T}: Add {R}, {W}, or {B}.
// End of the generated card header.
// Provisional (unread 74ae6ca5de96, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NomadOutpost
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1101,
            amount: 1,
        }),
    ])
    .card();
