// Generated from the card store by `just card header`: notes go below the end marker.
//! Deathbloom Gardener {2}{G}
//! Creature — Elf Druid, 1/1
//!
//! Deathtouch
//! {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (unread b7df4c7ccf9a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathbloomGardener
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();
