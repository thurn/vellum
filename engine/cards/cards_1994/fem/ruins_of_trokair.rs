// Generated from the card store by `just card header`: notes go below the end marker.
//! Ruins of Trokair
//! Land
//!
//! This land enters tapped.
//! {T}: Add {W}.
//! {T}, Sacrifice this land: Add {W}{W}.
// End of the generated card header.
// Provisional (unread 2d4fb72262ef, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RuinsOfTrokair
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        Ability::mana(tap_and_sacrifice(), ManaSet::of(ManaColor::White, 2)),
    ])
    .card();
