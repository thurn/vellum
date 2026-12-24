// Generated from the card store by `just card header`: notes go below the end marker.
//! Bog Wreckage
//! Land
//!
//! This land enters tapped.
//! {T}: Add {B}.
//! {T}, Sacrifice this land: Add one mana of any color.
// End of the generated card header.
// Provisional (unread 364cc6aa0d58, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BogWreckage
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::mana(tap_and_sacrifice(), ManaSet::any_color(1)),
    ])
    .card();
