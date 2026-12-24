// Generated from the card store by `just card header`: notes go below the end marker.
//! Overgrown Tomb
//! Land — Swamp Forest
//!
//! ({T}: Add {B} or {G}.)
//! As this land enters, you may pay 2 life. If you don't, it enters tapped.
// End of the generated card header.
// Provisional (unread 00936fcf76f5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OvergrownTomb
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::replacing(&Replacement::enters_tapped_unless_pay_life(2)),
    ])
    .card();
