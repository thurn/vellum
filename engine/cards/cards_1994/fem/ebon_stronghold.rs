// Generated from the card store by `just card header`: notes go below the end marker.
//! Ebon Stronghold
//! Land
//!
//! This land enters tapped.
//! {T}: Add {B}.
//! {T}, Sacrifice this land: Add {B}{B}.
// End of the generated card header.
// Provisional (unread b3e4b9fb3ec6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EbonStronghold
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::mana(tap_and_sacrifice(), ManaSet::of(ManaColor::Black, 2)),
    ])
    .card();
