// Generated from the card store by `just card header`: notes go below the end marker.
//! Dwarven Ruins
//! Land
//!
//! This land enters tapped.
//! {T}: Add {R}.
//! {T}, Sacrifice this land: Add {R}{R}.
// End of the generated card header.
// Provisional (unread dc0cac0bbf79, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DwarvenRuins
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::mana(tap_and_sacrifice(), ManaSet::of(ManaColor::Red, 2)),
    ])
    .card();
