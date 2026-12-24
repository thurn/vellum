// Generated from the card store by `just card header`: notes go below the end marker.
//! Abandoned Outpost
//! Land
//!
//! This land enters tapped.
//! {T}: Add {W}.
//! {T}, Sacrifice this land: Add one mana of any color.
// End of the generated card header.
// Provisional (unread 3aa2f9f724dc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbandonedOutpost
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        Ability::mana(tap_and_sacrifice(), ManaSet::any_color(1)),
    ])
    .card();
