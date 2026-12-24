// Generated from the card store by `just card header`: notes go below the end marker.
//! Gongaga, Reactor Town
//! Land — Town
//!
//! This land enters tapped.
//! {T}: Add {R} or {G}.
// End of the generated card header.
// Provisional (unread f86d715fa26f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GongagaReactorTown
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_1000,
            amount: 1,
        }),
    ])
    .card();
