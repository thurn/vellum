// Generated from the card store by `just card header`: notes go below the end marker.
//! Steward of Valeron {G}{W}
//! Creature — Human Druid Knight, 2/2
//!
//! Vigilance
//! {T}: Add {G}.
// End of the generated card header.
// Provisional (unread dceda1526bc3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StewardOfValeron
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])
    .card();
