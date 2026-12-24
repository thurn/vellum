// Generated from the card store by `just card header`: notes go below the end marker.
//! Guadosalam, Farplane Gateway
//! Land — Town
//!
//! This land enters tapped.
//! {T}: Add {G} or {U}.
// End of the generated card header.
// Provisional (unread 17b1d41fc5db, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GuadosalamFarplaneGateway
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0010,
            amount: 1,
        }),
    ])
    .card();
