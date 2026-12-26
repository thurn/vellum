// Generated from the card store by `just card header`: notes go below the end marker.
//! Nyxbloom Ancient {4}{G}{G}{G}
//! Enchantment Creature — Elemental, 5/5
//!
//! Trample
//! If you tap a permanent for mana, it produces three times as much of that mana instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TRIPLE_MANA: ManaChange = ManaChange::Multiplies {
    tapped: Filter::Any,
    by: 3,
};

pub static CARD: CardDef = Printed::NyxbloomAncient
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::mana_change(&TRIPLE_MANA)])
    .card();
