// Generated from the card store by `just card header`: notes go below the end marker.
//! Forsaken Sanctuary
//! Land
//!
//! This land enters tapped.
//! {T}: Add {W} or {B}.
// End of the generated card header.
// Provisional (unread 776228e92c8c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForsakenSanctuary
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0101,
            amount: 1,
        }),
    ])
    .card();
