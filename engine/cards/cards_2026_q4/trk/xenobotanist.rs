// Generated from the card store by `just card header`: notes go below the end marker.
//! Xenobotanist {1}{G}
//! Creature — Vulcan Scientist, 1/3
//!
//! {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (unread c805783e9709, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Xenobotanist
    .abilities(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();
